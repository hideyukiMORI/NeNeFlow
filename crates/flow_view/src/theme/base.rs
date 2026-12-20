pub(super) struct Base {
    pub(super) name: &'static str,
    pub(super) paper: u32,
    pub(super) panel: u32,
    pub(super) band: u32,
    pub(super) focus: u32,
    pub(super) light: bool,
}

const fn dark(name: &'static str, colors: [u32; 4]) -> Base {
    let [paper, panel, band, focus] = colors;
    Base {
        name,
        paper,
        panel,
        band,
        focus,
        light: false,
    }
}

const fn light(name: &'static str, colors: [u32; 4]) -> Base {
    Base {
        light: true,
        ..dark(name, colors)
    }
}

pub(super) const BASES: [Base; 25] = [
    dark("Navy", [0x0a1425, 0x11223b, 0x0e1b31, 0x16385e]),
    dark("Ocean", [0x061e2b, 0x0c3040, 0x092735, 0x0f3d50]),
    dark("Ink", [0x0d1020, 0x1a2035, 0x12182b, 0x2b3350]),
    dark("Storm", [0x151f2c, 0x222f40, 0x182736, 0x2c3a4c]),
    dark("Cobalt", [0x071332, 0x142355, 0x0c1c43, 0x1c3564]),
    dark("Carbon", [0x101216, 0x1c1f26, 0x15181f, 0x333944]),
    dark("Onyx", [0x030407, 0x101115, 0x090b0f, 0x24262e]),
    dark("Graphite", [0x1b1c20, 0x2a2b31, 0x222327, 0x36383f]),
    dark("Mocha", [0x221919, 0x332726, 0x291e1e, 0x433231]),
    dark("Copper", [0x24170e, 0x372417, 0x2d1d14, 0x463322]),
    dark("Pine", [0x0a1c19, 0x112f2a, 0x0e2521, 0x193d37]),
    dark("Lagoon", [0x03191e, 0x082b31, 0x052329, 0x0a383f]),
    dark("Moss", [0x121c10, 0x212d1e, 0x192517, 0x303b29]),
    dark("Plum", [0x201321, 0x302034, 0x29182d, 0x432d4b]),
    dark("Berry", [0x260f1c, 0x3a192b, 0x301223, 0x4c263e]),
    light("Frost", [0xf4f8ff, 0xffffff, 0xe7effb, 0xd5e6fc]),
    light("Porcelain", [0xffffff, 0xf5f7fa, 0xebedf2, 0xdfe5ed]),
    light("Silver", [0xe8edf3, 0xf5f8fc, 0xdfe5ed, 0xd1dce9]),
    light("Glacier", [0xeffbfe, 0xf8feff, 0xddf3fa, 0xc9e9f6]),
    light("Mint", [0xeffaf4, 0xfbfffc, 0xe0f3e9, 0xcdebdc]),
    light("Linen", [0xf9f5ec, 0xfffdfa, 0xf2ebdc, 0xeae1cd]),
    light("Sand", [0xfff4df, 0xfffbf3, 0xf9eace, 0xf1dbb7]),
    light("Sakura", [0xfff3f6, 0xfffbfc, 0xfae7ee, 0xf7d9e3]),
    light("Lilac", [0xf7f4ff, 0xfdfbff, 0xebe6fa, 0xe2dbf7]),
    light("Sage", [0xf1f6ea, 0xfbfff8, 0xe6efdd, 0xdbe8ce]),
];
