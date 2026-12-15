use fdt::{Fdt, InterruptSpec};

use crate::hw::devicetree::{self, InterruptParent, MmioDevice};
use crate::hw::mmio::TypedMmio;
use crate::irq::{Controller, Line, Pending};

const COMPATIBLE: &[&str] = &["arm,gic-400", "arm,cortex-a15-gic"];

const GICD_CTLR: usize = 0x000;
const GICD_TYPER: usize = 0x004;
const GICD_ISENABLER: usize = 0x100;
const GICD_ICENABLER: usize = 0x180;
const GICD_ICPENDR: usize = 0x280;
const GICD_IPRIORITYR: usize = 0x400;
const GICD_ITARGETSR: usize = 0x800;
const GICD_ICFGR: usize = 0xc00;

const BIT_REGS: usize = 32;
const BYTE_REGS: usize = 255;
const CFG_REGS: usize = 64;

const GICC_CTLR: usize = 0x00;
const GICC_PMR: usize = 0x04;
const GICC_BPR: usize = 0x08;
const GICC_IAR: usize = 0x0c;
const GICC_EOIR: usize = 0x10;

const DEFAULT_PRIORITY: u32 = 0xa0a0_a0a0;
const PRIORITY_MASK: u32 = 0xf0;
const INTID_MASK: u32 = 0x3ff;
const MAX_LINES: u32 = 1020;
const PPI_BASE: u32 = 16;
const SPI_BASE: u32 = 32;
const PPI_COUNT: u32 = 16;

const SPEC_SPI: u32 = 0;
const SPEC_PPI: u32 = 1;

pub struct GicDistributor;

impl MmioDevice for GicDistributor {
    const COMPATIBLE: &'static [&'static str] = COMPATIBLE;
    const MMIO_SIZE: usize = 0x1000;
}

pub struct GicCpuInterface;

impl MmioDevice for GicCpuInterface {
    const COMPATIBLE: &'static [&'static str] = COMPATIBLE;
    const MMIO_SIZE: usize = GICC_EOIR + 4;
}

pub struct Gic400 {
    dist: TypedMmio<GicDistributor>,
    cpu: TypedMmio<GicCpuInterface>,
    phandle: u32,
    lines: u32,
}

impl Gic400 {
    pub fn probe(fdt: &Fdt) -> Option<Self> {
        let path = devicetree::find_compatible::<GicDistributor>(fdt)?;
        let dist: TypedMmio<GicDistributor> = devicetree::probe_reg(fdt, &path, 0)?;
        let cpu = devicetree::probe_reg(fdt, &path, 1)?;
        let phandle = fdt.find_node(&path)?.phandle()?;
        let lines = ((dist.read32::<GICD_TYPER>() & 0x1f) + 1) * 32;
        Some(Self {
            dist,
            cpu,
            phandle,
            lines: lines.min(MAX_LINES),
        })
    }

    pub fn init(&self) {
        self.dist.write32::<GICD_CTLR>(0);

        let this_cpu = self.dist.read32_at::<GICD_ITARGETSR, BYTE_REGS>(0) & 0xff;
        let lines = self.lines as usize;
        for i in 1..lines / 32 {
            self.dist.write32_at::<GICD_ICENABLER, BIT_REGS>(i, !0);
            self.dist.write32_at::<GICD_ICPENDR, BIT_REGS>(i, !0);
        }
        for i in 8..lines / 4 {
            self.dist
                .write32_at::<GICD_IPRIORITYR, BYTE_REGS>(i, DEFAULT_PRIORITY);
            self.dist
                .write32_at::<GICD_ITARGETSR, BYTE_REGS>(i, this_cpu * 0x0101_0101);
        }
        for i in 2..lines / 16 {
            self.dist.write32_at::<GICD_ICFGR, CFG_REGS>(i, 0);
        }

        self.dist.write32::<GICD_CTLR>(1);
        self.init_cpu();
    }

    pub fn init_cpu(&self) {
        self.dist.write32_at::<GICD_ICENABLER, BIT_REGS>(0, !0);
        self.dist.write32_at::<GICD_ICPENDR, BIT_REGS>(0, !0);
        for i in 0..8 {
            self.dist
                .write32_at::<GICD_IPRIORITYR, BYTE_REGS>(i, DEFAULT_PRIORITY);
        }
        self.cpu.write32::<GICC_PMR>(PRIORITY_MASK);
        self.cpu.write32::<GICC_BPR>(0);
        self.cpu.write32::<GICC_CTLR>(1);
    }

    fn bit(&self, line: Line) -> Option<(usize, u32)> {
        (line.0 < self.lines).then(|| ((line.0 / 32) as usize, 1 << (line.0 % 32)))
    }
}

impl Controller for Gic400 {
    fn enable(&self, line: Line) {
        if let Some((reg, bit)) = self.bit(line) {
            self.dist.write32_at::<GICD_ISENABLER, BIT_REGS>(reg, bit);
        }
    }

    fn disable(&self, line: Line) {
        if let Some((reg, bit)) = self.bit(line) {
            self.dist.write32_at::<GICD_ICENABLER, BIT_REGS>(reg, bit);
        }
    }

    fn claim(&self) -> Option<Pending> {
        let iar = self.cpu.read32::<GICC_IAR>();
        let id = iar & INTID_MASK;
        (id < MAX_LINES).then_some(Pending {
            line: Line(id),
            ack: iar,
        })
    }

    fn complete(&self, pending: Pending) {
        self.cpu.write32::<GICC_EOIR>(pending.ack);
    }
}

impl InterruptParent for Gic400 {
    fn translate(&self, spec: &InterruptSpec) -> Option<Line> {
        if spec.controller != self.phandle {
            return None;
        }
        let id = match *spec.cells() {
            [SPEC_SPI, n, _] => SPI_BASE.checked_add(n)?,
            [SPEC_PPI, n, _] if n < PPI_COUNT => PPI_BASE + n,
            _ => return None,
        };
        (id < self.lines).then_some(Line(id))
    }
}
