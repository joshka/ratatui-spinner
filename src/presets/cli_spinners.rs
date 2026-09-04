//! Presets adapted from the MIT-licensed `spinners` and `cli-spinners` catalogs.

use core::time::Duration;

use crate::Preset;

/// The `Dots` spinner (10 frames at 80 ms per frame).
pub const DOTS: Preset = Preset::new(
    "Dots",
    &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"],
    Duration::from_millis(80),
);

/// The `Dots2` spinner (8 frames at 80 ms per frame).
pub const DOTS_2: Preset = Preset::new(
    "Dots2",
    &["⣾", "⣽", "⣻", "⢿", "⡿", "⣟", "⣯", "⣷"],
    Duration::from_millis(80),
);

/// The `Dots3` spinner (10 frames at 80 ms per frame).
pub const DOTS_3: Preset = Preset::new(
    "Dots3",
    &["⠋", "⠙", "⠚", "⠞", "⠖", "⠦", "⠴", "⠲", "⠳", "⠓"],
    Duration::from_millis(80),
);

/// The `Dots4` spinner (14 frames at 80 ms per frame).
pub const DOTS_4: Preset = Preset::new(
    "Dots4",
    &[
        "⠄", "⠆", "⠇", "⠋", "⠙", "⠸", "⠰", "⠠", "⠰", "⠸", "⠙", "⠋", "⠇", "⠆",
    ],
    Duration::from_millis(80),
);

/// The `Dots5` spinner (17 frames at 80 ms per frame).
pub const DOTS_5: Preset = Preset::new(
    "Dots5",
    &[
        "⠋", "⠙", "⠚", "⠒", "⠂", "⠂", "⠒", "⠲", "⠴", "⠦", "⠖", "⠒", "⠐", "⠐", "⠒", "⠓", "⠋",
    ],
    Duration::from_millis(80),
);

/// The `Dots6` spinner (24 frames at 80 ms per frame).
pub const DOTS_6: Preset = Preset::new(
    "Dots6",
    &[
        "⠁", "⠉", "⠙", "⠚", "⠒", "⠂", "⠂", "⠒", "⠲", "⠴", "⠤", "⠄", "⠄", "⠤", "⠴", "⠲", "⠒", "⠂",
        "⠂", "⠒", "⠚", "⠙", "⠉", "⠁",
    ],
    Duration::from_millis(80),
);

/// The `Dots7` spinner (24 frames at 80 ms per frame).
pub const DOTS_7: Preset = Preset::new(
    "Dots7",
    &[
        "⠈", "⠉", "⠋", "⠓", "⠒", "⠐", "⠐", "⠒", "⠖", "⠦", "⠤", "⠠", "⠠", "⠤", "⠦", "⠖", "⠒", "⠐",
        "⠐", "⠒", "⠓", "⠋", "⠉", "⠈",
    ],
    Duration::from_millis(80),
);

/// The `Dots8` spinner (29 frames at 80 ms per frame).
pub const DOTS_8: Preset = Preset::new(
    "Dots8",
    &[
        "⠁", "⠁", "⠉", "⠙", "⠚", "⠒", "⠂", "⠂", "⠒", "⠲", "⠴", "⠤", "⠄", "⠄", "⠤", "⠠", "⠠", "⠤",
        "⠦", "⠖", "⠒", "⠐", "⠐", "⠒", "⠓", "⠋", "⠉", "⠈", "⠈",
    ],
    Duration::from_millis(80),
);

/// The `Dots9` spinner (8 frames at 80 ms per frame).
pub const DOTS_9: Preset = Preset::new(
    "Dots9",
    &["⢹", "⢺", "⢼", "⣸", "⣇", "⡧", "⡗", "⡏"],
    Duration::from_millis(80),
);

/// The `Dots10` spinner (7 frames at 80 ms per frame).
pub const DOTS_10: Preset = Preset::new(
    "Dots10",
    &["⢄", "⢂", "⢁", "⡁", "⡈", "⡐", "⡠"],
    Duration::from_millis(80),
);

/// The `Dots11` spinner (8 frames at 100 ms per frame).
pub const DOTS_11: Preset = Preset::new(
    "Dots11",
    &["⠁", "⠂", "⠄", "⡀", "⢀", "⠠", "⠐", "⠈"],
    Duration::from_millis(100),
);

/// The `Dots12` spinner (56 frames at 80 ms per frame).
pub const DOTS_12: Preset = Preset::new(
    "Dots12",
    &[
        "⢀⠀", "⡀⠀", "⠄⠀", "⢂⠀", "⡂⠀", "⠅⠀", "⢃⠀", "⡃⠀", "⠍⠀", "⢋⠀", "⡋⠀", "⠍⠁", "⢋⠁", "⡋⠁", "⠍⠉",
        "⠋⠉", "⠋⠉", "⠉⠙", "⠉⠙", "⠉⠩", "⠈⢙", "⠈⡙", "⢈⠩", "⡀⢙", "⠄⡙", "⢂⠩", "⡂⢘", "⠅⡘", "⢃⠨", "⡃⢐",
        "⠍⡐", "⢋⠠", "⡋⢀", "⠍⡁", "⢋⠁", "⡋⠁", "⠍⠉", "⠋⠉", "⠋⠉", "⠉⠙", "⠉⠙", "⠉⠩", "⠈⢙", "⠈⡙", "⠈⠩",
        "⠀⢙", "⠀⡙", "⠀⠩", "⠀⢘", "⠀⡘", "⠀⠨", "⠀⢐", "⠀⡐", "⠀⠠", "⠀⢀", "⠀⡀",
    ],
    Duration::from_millis(80),
);

/// The `Dots8Bit` spinner (256 frames at 80 ms per frame).
pub const DOTS_8_BIT: Preset = Preset::new(
    "Dots8Bit",
    &[
        "⠀", "⠁", "⠂", "⠃", "⠄", "⠅", "⠆", "⠇", "⡀", "⡁", "⡂", "⡃", "⡄", "⡅", "⡆", "⡇", "⠈", "⠉",
        "⠊", "⠋", "⠌", "⠍", "⠎", "⠏", "⡈", "⡉", "⡊", "⡋", "⡌", "⡍", "⡎", "⡏", "⠐", "⠑", "⠒", "⠓",
        "⠔", "⠕", "⠖", "⠗", "⡐", "⡑", "⡒", "⡓", "⡔", "⡕", "⡖", "⡗", "⠘", "⠙", "⠚", "⠛", "⠜", "⠝",
        "⠞", "⠟", "⡘", "⡙", "⡚", "⡛", "⡜", "⡝", "⡞", "⡟", "⠠", "⠡", "⠢", "⠣", "⠤", "⠥", "⠦", "⠧",
        "⡠", "⡡", "⡢", "⡣", "⡤", "⡥", "⡦", "⡧", "⠨", "⠩", "⠪", "⠫", "⠬", "⠭", "⠮", "⠯", "⡨", "⡩",
        "⡪", "⡫", "⡬", "⡭", "⡮", "⡯", "⠰", "⠱", "⠲", "⠳", "⠴", "⠵", "⠶", "⠷", "⡰", "⡱", "⡲", "⡳",
        "⡴", "⡵", "⡶", "⡷", "⠸", "⠹", "⠺", "⠻", "⠼", "⠽", "⠾", "⠿", "⡸", "⡹", "⡺", "⡻", "⡼", "⡽",
        "⡾", "⡿", "⢀", "⢁", "⢂", "⢃", "⢄", "⢅", "⢆", "⢇", "⣀", "⣁", "⣂", "⣃", "⣄", "⣅", "⣆", "⣇",
        "⢈", "⢉", "⢊", "⢋", "⢌", "⢍", "⢎", "⢏", "⣈", "⣉", "⣊", "⣋", "⣌", "⣍", "⣎", "⣏", "⢐", "⢑",
        "⢒", "⢓", "⢔", "⢕", "⢖", "⢗", "⣐", "⣑", "⣒", "⣓", "⣔", "⣕", "⣖", "⣗", "⢘", "⢙", "⢚", "⢛",
        "⢜", "⢝", "⢞", "⢟", "⣘", "⣙", "⣚", "⣛", "⣜", "⣝", "⣞", "⣟", "⢠", "⢡", "⢢", "⢣", "⢤", "⢥",
        "⢦", "⢧", "⣠", "⣡", "⣢", "⣣", "⣤", "⣥", "⣦", "⣧", "⢨", "⢩", "⢪", "⢫", "⢬", "⢭", "⢮", "⢯",
        "⣨", "⣩", "⣪", "⣫", "⣬", "⣭", "⣮", "⣯", "⢰", "⢱", "⢲", "⢳", "⢴", "⢵", "⢶", "⢷", "⣰", "⣱",
        "⣲", "⣳", "⣴", "⣵", "⣶", "⣷", "⢸", "⢹", "⢺", "⢻", "⢼", "⢽", "⢾", "⢿", "⣸", "⣹", "⣺", "⣻",
        "⣼", "⣽", "⣾", "⣿",
    ],
    Duration::from_millis(80),
);

/// The `Line` spinner (4 frames at 130 ms per frame).
pub const LINE: Preset = Preset::new("Line", &["-", "\\", "|", "/"], Duration::from_millis(130));

/// The `Line2` spinner (6 frames at 100 ms per frame).
pub const LINE_2: Preset = Preset::new(
    "Line2",
    &["⠂", "-", "–", "—", "–", "-"],
    Duration::from_millis(100),
);

/// The `Pipe` spinner (8 frames at 100 ms per frame).
pub const PIPE: Preset = Preset::new(
    "Pipe",
    &["┤", "┘", "┴", "└", "├", "┌", "┬", "┐"],
    Duration::from_millis(100),
);

/// The `SimpleDots` spinner (4 frames at 400 ms per frame).
pub const SIMPLE_DOTS: Preset = Preset::new(
    "SimpleDots",
    &[".  ", ".. ", "...", "   "],
    Duration::from_millis(400),
);

/// The `SimpleDotsScrolling` spinner (6 frames at 200 ms per frame).
pub const SIMPLE_DOTS_SCROLLING: Preset = Preset::new(
    "SimpleDotsScrolling",
    &[".  ", ".. ", "...", " ..", "  .", "   "],
    Duration::from_millis(200),
);

/// The `Star` spinner (6 frames at 70 ms per frame).
pub const STAR: Preset = Preset::new(
    "Star",
    &["✶", "✸", "✹", "✺", "✹", "✷"],
    Duration::from_millis(70),
);

/// The `Star2` spinner (3 frames at 80 ms per frame).
pub const STAR_2: Preset = Preset::new("Star2", &["+", "x", "*"], Duration::from_millis(80));

/// The `Flip` spinner (12 frames at 70 ms per frame).
pub const FLIP: Preset = Preset::new(
    "Flip",
    &["_", "_", "_", "-", "`", "`", "'", "´", "-", "_", "_", "_"],
    Duration::from_millis(70),
);

/// The `Hamburger` spinner (3 frames at 100 ms per frame).
pub const HAMBURGER: Preset =
    Preset::new("Hamburger", &["☱", "☲", "☴"], Duration::from_millis(100));

/// The `GrowVertical` spinner (10 frames at 120 ms per frame).
pub const GROW_VERTICAL: Preset = Preset::new(
    "GrowVertical",
    &["▁", "▃", "▄", "▅", "▆", "▇", "▆", "▅", "▄", "▃"],
    Duration::from_millis(120),
);

/// The `GrowHorizontal` spinner (12 frames at 120 ms per frame).
pub const GROW_HORIZONTAL: Preset = Preset::new(
    "GrowHorizontal",
    &["▏", "▎", "▍", "▌", "▋", "▊", "▉", "▊", "▋", "▌", "▍", "▎"],
    Duration::from_millis(120),
);

/// The `Balloon` spinner (7 frames at 140 ms per frame).
pub const BALLOON: Preset = Preset::new(
    "Balloon",
    &[" ", ".", "o", "O", "@", "*", " "],
    Duration::from_millis(140),
);

/// The `Balloon2` spinner (7 frames at 120 ms per frame).
pub const BALLOON_2: Preset = Preset::new(
    "Balloon2",
    &[".", "o", "O", "°", "O", "o", "."],
    Duration::from_millis(120),
);

/// The `Noise` spinner (3 frames at 100 ms per frame).
pub const NOISE: Preset = Preset::new("Noise", &["▓", "▒", "░"], Duration::from_millis(100));

/// The `Bounce` spinner (4 frames at 120 ms per frame).
pub const BOUNCE: Preset = Preset::new("Bounce", &["⠁", "⠂", "⠄", "⠂"], Duration::from_millis(120));

/// The `BoxBounce` spinner (4 frames at 120 ms per frame).
pub const BOX_BOUNCE: Preset = Preset::new(
    "BoxBounce",
    &["▖", "▘", "▝", "▗"],
    Duration::from_millis(120),
);

/// The `BoxBounce2` spinner (4 frames at 100 ms per frame).
pub const BOX_BOUNCE_2: Preset = Preset::new(
    "BoxBounce2",
    &["▌", "▀", "▐", "▄"],
    Duration::from_millis(100),
);

/// The `Triangle` spinner (4 frames at 50 ms per frame).
pub const TRIANGLE: Preset =
    Preset::new("Triangle", &["◢", "◣", "◤", "◥"], Duration::from_millis(50));

/// The `Arc` spinner (6 frames at 100 ms per frame).
pub const ARC: Preset = Preset::new(
    "Arc",
    &["◜", "◠", "◝", "◞", "◡", "◟"],
    Duration::from_millis(100),
);

/// The `Circle` spinner (3 frames at 120 ms per frame).
pub const CIRCLE: Preset = Preset::new("Circle", &["◡", "⊙", "◠"], Duration::from_millis(120));

/// The `SquareCorners` spinner (4 frames at 180 ms per frame).
pub const SQUARE_CORNERS: Preset = Preset::new(
    "SquareCorners",
    &["◰", "◳", "◲", "◱"],
    Duration::from_millis(180),
);

/// The `CircleQuarters` spinner (4 frames at 120 ms per frame).
pub const CIRCLE_QUARTERS: Preset = Preset::new(
    "CircleQuarters",
    &["◴", "◷", "◶", "◵"],
    Duration::from_millis(120),
);

/// The `CircleHalves` spinner (4 frames at 50 ms per frame).
pub const CIRCLE_HALVES: Preset = Preset::new(
    "CircleHalves",
    &["◐", "◓", "◑", "◒"],
    Duration::from_millis(50),
);

/// The `Squish` spinner (2 frames at 100 ms per frame).
pub const SQUISH: Preset = Preset::new("Squish", &["╫", "╪"], Duration::from_millis(100));

/// The `Toggle` spinner (2 frames at 250 ms per frame).
pub const TOGGLE: Preset = Preset::new("Toggle", &["⊶", "⊷"], Duration::from_millis(250));

/// The `Toggle2` spinner (2 frames at 80 ms per frame).
pub const TOGGLE_2: Preset = Preset::new("Toggle2", &["▫", "▪"], Duration::from_millis(80));

/// The `Toggle3` spinner (2 frames at 120 ms per frame).
pub const TOGGLE_3: Preset = Preset::new("Toggle3", &["□", "■"], Duration::from_millis(120));

/// The `Toggle4` spinner (4 frames at 100 ms per frame).
pub const TOGGLE_4: Preset =
    Preset::new("Toggle4", &["■", "□", "▪", "▫"], Duration::from_millis(100));

/// The `Toggle5` spinner (2 frames at 100 ms per frame).
pub const TOGGLE_5: Preset = Preset::new("Toggle5", &["▮", "▯"], Duration::from_millis(100));

/// The `Toggle6` spinner (2 frames at 300 ms per frame).
pub const TOGGLE_6: Preset = Preset::new("Toggle6", &["ဝ", "၀"], Duration::from_millis(300));

/// The `Toggle7` spinner (2 frames at 80 ms per frame).
pub const TOGGLE_7: Preset = Preset::new("Toggle7", &["⦾", "⦿"], Duration::from_millis(80));

/// The `Toggle8` spinner (2 frames at 100 ms per frame).
pub const TOGGLE_8: Preset = Preset::new("Toggle8", &["◍", "◌"], Duration::from_millis(100));

/// The `Toggle9` spinner (2 frames at 100 ms per frame).
pub const TOGGLE_9: Preset = Preset::new("Toggle9", &["◉", "◎"], Duration::from_millis(100));

/// The `Toggle10` spinner (3 frames at 100 ms per frame).
pub const TOGGLE_10: Preset =
    Preset::new("Toggle10", &["㊂", "㊀", "㊁"], Duration::from_millis(100));

/// The `Toggle11` spinner (2 frames at 50 ms per frame).
pub const TOGGLE_11: Preset = Preset::new("Toggle11", &["⧇", "⧆"], Duration::from_millis(50));

/// The `Toggle12` spinner (2 frames at 120 ms per frame).
pub const TOGGLE_12: Preset = Preset::new("Toggle12", &["☗", "☖"], Duration::from_millis(120));

/// The `Toggle13` spinner (3 frames at 80 ms per frame).
pub const TOGGLE_13: Preset = Preset::new("Toggle13", &["=", "*", "-"], Duration::from_millis(80));

/// The `Arrow` spinner (8 frames at 100 ms per frame).
pub const ARROW: Preset = Preset::new(
    "Arrow",
    &["←", "↖", "↑", "↗", "→", "↘", "↓", "↙"],
    Duration::from_millis(100),
);

/// The `Arrow2` spinner (8 frames at 80 ms per frame).
pub const ARROW_2: Preset = Preset::new(
    "Arrow2",
    &["⬆️ ", "↗️ ", "➡️ ", "↘️ ", "⬇️ ", "↙️ ", "⬅️ ", "↖️ "],
    Duration::from_millis(80),
);

/// The `Arrow3` spinner (6 frames at 120 ms per frame).
pub const ARROW_3: Preset = Preset::new(
    "Arrow3",
    &["▹▹▹▹▹", "▸▹▹▹▹", "▹▸▹▹▹", "▹▹▸▹▹", "▹▹▹▸▹", "▹▹▹▹▸"],
    Duration::from_millis(120),
);

/// The `BouncingBar` spinner (15 frames at 80 ms per frame).
pub const BOUNCING_BAR: Preset = Preset::new(
    "BouncingBar",
    &[
        "[    ]", "[=   ]", "[==  ]", "[=== ]", "[ ===]", "[  ==]", "[   =]", "[    ]", "[   =]",
        "[  ==]", "[ ===]", "[====]", "[=== ]", "[==  ]", "[=   ]",
    ],
    Duration::from_millis(80),
);

/// The `BouncingBall` spinner (10 frames at 80 ms per frame).
pub const BOUNCING_BALL: Preset = Preset::new(
    "BouncingBall",
    &[
        "( ●    )",
        "(  ●   )",
        "(   ●  )",
        "(    ● )",
        "(     ●)",
        "(    ● )",
        "(   ●  )",
        "(  ●   )",
        "( ●    )",
        "(●     )",
    ],
    Duration::from_millis(80),
);

/// The `Smiley` spinner (2 frames at 200 ms per frame).
pub const SMILEY: Preset = Preset::new("Smiley", &["😄 ", "😝 "], Duration::from_millis(200));

/// The `Monkey` spinner (4 frames at 300 ms per frame).
pub const MONKEY: Preset = Preset::new(
    "Monkey",
    &["🙈 ", "🙈 ", "🙉 ", "🙊 "],
    Duration::from_millis(300),
);

/// The `Hearts` spinner (5 frames at 100 ms per frame).
pub const HEARTS: Preset = Preset::new(
    "Hearts",
    &["💛 ", "💙 ", "💜 ", "💚 ", "❤️ "],
    Duration::from_millis(100),
);

/// The `Clock` spinner (12 frames at 100 ms per frame).
pub const CLOCK: Preset = Preset::new(
    "Clock",
    &[
        "🕛 ", "🕐 ", "🕑 ", "🕒 ", "🕓 ", "🕔 ", "🕕 ", "🕖 ", "🕗 ", "🕘 ", "🕙 ", "🕚 ",
    ],
    Duration::from_millis(100),
);

/// The `Earth` spinner (3 frames at 180 ms per frame).
pub const EARTH: Preset = Preset::new("Earth", &["🌍 ", "🌎 ", "🌏 "], Duration::from_millis(180));

/// The `Material` spinner (92 frames at 17 ms per frame).
pub const MATERIAL: Preset = Preset::new(
    "Material",
    &[
        "█▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁",
        "██▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁",
        "███▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁",
        "████▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁",
        "██████▁▁▁▁▁▁▁▁▁▁▁▁▁▁",
        "██████▁▁▁▁▁▁▁▁▁▁▁▁▁▁",
        "███████▁▁▁▁▁▁▁▁▁▁▁▁▁",
        "████████▁▁▁▁▁▁▁▁▁▁▁▁",
        "█████████▁▁▁▁▁▁▁▁▁▁▁",
        "█████████▁▁▁▁▁▁▁▁▁▁▁",
        "██████████▁▁▁▁▁▁▁▁▁▁",
        "███████████▁▁▁▁▁▁▁▁▁",
        "█████████████▁▁▁▁▁▁▁",
        "██████████████▁▁▁▁▁▁",
        "██████████████▁▁▁▁▁▁",
        "▁██████████████▁▁▁▁▁",
        "▁██████████████▁▁▁▁▁",
        "▁██████████████▁▁▁▁▁",
        "▁▁██████████████▁▁▁▁",
        "▁▁▁██████████████▁▁▁",
        "▁▁▁▁█████████████▁▁▁",
        "▁▁▁▁██████████████▁▁",
        "▁▁▁▁██████████████▁▁",
        "▁▁▁▁▁██████████████▁",
        "▁▁▁▁▁██████████████▁",
        "▁▁▁▁▁██████████████▁",
        "▁▁▁▁▁▁██████████████",
        "▁▁▁▁▁▁██████████████",
        "▁▁▁▁▁▁▁█████████████",
        "▁▁▁▁▁▁▁█████████████",
        "▁▁▁▁▁▁▁▁████████████",
        "▁▁▁▁▁▁▁▁████████████",
        "▁▁▁▁▁▁▁▁▁███████████",
        "▁▁▁▁▁▁▁▁▁███████████",
        "▁▁▁▁▁▁▁▁▁▁██████████",
        "▁▁▁▁▁▁▁▁▁▁██████████",
        "▁▁▁▁▁▁▁▁▁▁▁▁████████",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁███████",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁██████",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁█████",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁█████",
        "█▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁████",
        "██▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁███",
        "██▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁███",
        "███▁▁▁▁▁▁▁▁▁▁▁▁▁▁███",
        "████▁▁▁▁▁▁▁▁▁▁▁▁▁▁██",
        "█████▁▁▁▁▁▁▁▁▁▁▁▁▁▁█",
        "█████▁▁▁▁▁▁▁▁▁▁▁▁▁▁█",
        "██████▁▁▁▁▁▁▁▁▁▁▁▁▁█",
        "████████▁▁▁▁▁▁▁▁▁▁▁▁",
        "█████████▁▁▁▁▁▁▁▁▁▁▁",
        "█████████▁▁▁▁▁▁▁▁▁▁▁",
        "█████████▁▁▁▁▁▁▁▁▁▁▁",
        "█████████▁▁▁▁▁▁▁▁▁▁▁",
        "███████████▁▁▁▁▁▁▁▁▁",
        "████████████▁▁▁▁▁▁▁▁",
        "████████████▁▁▁▁▁▁▁▁",
        "██████████████▁▁▁▁▁▁",
        "██████████████▁▁▁▁▁▁",
        "▁██████████████▁▁▁▁▁",
        "▁██████████████▁▁▁▁▁",
        "▁▁▁█████████████▁▁▁▁",
        "▁▁▁▁▁████████████▁▁▁",
        "▁▁▁▁▁████████████▁▁▁",
        "▁▁▁▁▁▁███████████▁▁▁",
        "▁▁▁▁▁▁▁▁█████████▁▁▁",
        "▁▁▁▁▁▁▁▁█████████▁▁▁",
        "▁▁▁▁▁▁▁▁▁█████████▁▁",
        "▁▁▁▁▁▁▁▁▁█████████▁▁",
        "▁▁▁▁▁▁▁▁▁▁█████████▁",
        "▁▁▁▁▁▁▁▁▁▁▁████████▁",
        "▁▁▁▁▁▁▁▁▁▁▁████████▁",
        "▁▁▁▁▁▁▁▁▁▁▁▁███████▁",
        "▁▁▁▁▁▁▁▁▁▁▁▁███████▁",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁███████",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁███████",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁█████",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁████",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁████",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁████",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁███",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁███",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁██",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁██",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁██",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁█",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁█",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁█",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁",
        "▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁",
    ],
    Duration::from_millis(17),
);

/// The `Moon` spinner (8 frames at 80 ms per frame).
pub const MOON: Preset = Preset::new(
    "Moon",
    &["🌑 ", "🌒 ", "🌓 ", "🌔 ", "🌕 ", "🌖 ", "🌗 ", "🌘 "],
    Duration::from_millis(80),
);

/// The `Runner` spinner (2 frames at 140 ms per frame).
pub const RUNNER: Preset = Preset::new("Runner", &["🚶 ", "🏃 "], Duration::from_millis(140));

/// The `Pong` spinner (30 frames at 80 ms per frame).
pub const PONG: Preset = Preset::new(
    "Pong",
    &[
        "▐⠂       ▌",
        "▐⠈       ▌",
        "▐ ⠂      ▌",
        "▐ ⠠      ▌",
        "▐  ⡀     ▌",
        "▐  ⠠     ▌",
        "▐   ⠂    ▌",
        "▐   ⠈    ▌",
        "▐    ⠂   ▌",
        "▐    ⠠   ▌",
        "▐     ⡀  ▌",
        "▐     ⠠  ▌",
        "▐      ⠂ ▌",
        "▐      ⠈ ▌",
        "▐       ⠂▌",
        "▐       ⠠▌",
        "▐       ⡀▌",
        "▐      ⠠ ▌",
        "▐      ⠂ ▌",
        "▐     ⠈  ▌",
        "▐     ⠂  ▌",
        "▐    ⠠   ▌",
        "▐    ⡀   ▌",
        "▐   ⠠    ▌",
        "▐   ⠂    ▌",
        "▐  ⠈     ▌",
        "▐  ⠂     ▌",
        "▐ ⠠      ▌",
        "▐ ⡀      ▌",
        "▐⠠       ▌",
    ],
    Duration::from_millis(80),
);

/// The `Shark` spinner (26 frames at 120 ms per frame).
pub const SHARK: Preset = Preset::new(
    "Shark",
    &[
        "▐|\\____________▌",
        "▐_|\\___________▌",
        "▐__|\\__________▌",
        "▐___|\\_________▌",
        "▐____|\\________▌",
        "▐_____|\\_______▌",
        "▐______|\\______▌",
        "▐_______|\\_____▌",
        "▐________|\\____▌",
        "▐_________|\\___▌",
        "▐__________|\\__▌",
        "▐___________|\\_▌",
        "▐____________|\\▌",
        "▐____________/|▌",
        "▐___________/|_▌",
        "▐__________/|__▌",
        "▐_________/|___▌",
        "▐________/|____▌",
        "▐_______/|_____▌",
        "▐______/|______▌",
        "▐_____/|_______▌",
        "▐____/|________▌",
        "▐___/|_________▌",
        "▐__/|__________▌",
        "▐_/|___________▌",
        "▐/|____________▌",
    ],
    Duration::from_millis(120),
);

/// The `Dqpb` spinner (4 frames at 100 ms per frame).
pub const DQPB: Preset = Preset::new("Dqpb", &["d", "q", "p", "b"], Duration::from_millis(100));

/// The `Weather` spinner (23 frames at 100 ms per frame).
pub const WEATHER: Preset = Preset::new(
    "Weather",
    &[
        "☀️ ", "☀️ ", "☀️ ", "🌤 ", "⛅️ ", "🌥 ", "☁️ ", "🌧 ", "🌨 ", "🌧 ", "🌨 ", "🌧 ", "🌨 ", "⛈ ",
        "🌨 ", "🌧 ", "🌨 ", "☁️ ", "🌥 ", "⛅️ ", "🌤 ", "☀️ ", "☀️ ",
    ],
    Duration::from_millis(100),
);

/// The `Christmas` spinner (2 frames at 400 ms per frame).
pub const CHRISTMAS: Preset = Preset::new("Christmas", &["🌲", "🎄"], Duration::from_millis(400));

/// The `Grenade` spinner (14 frames at 80 ms per frame).
pub const GRENADE: Preset = Preset::new(
    "Grenade",
    &[
        "،  ", "′  ", " ´ ", " ‾ ", "  ⸌", "  ⸊", "  |", "  ⁎", "  ⁕", " ෴ ", "  ⁓", "   ", "   ",
        "   ",
    ],
    Duration::from_millis(80),
);

/// The `Point` spinner (5 frames at 125 ms per frame).
pub const POINT: Preset = Preset::new(
    "Point",
    &["∙∙∙", "●∙∙", "∙●∙", "∙∙●", "∙∙∙"],
    Duration::from_millis(125),
);

/// The `Layer` spinner (3 frames at 150 ms per frame).
pub const LAYER: Preset = Preset::new("Layer", &["-", "=", "≡"], Duration::from_millis(150));

/// The `BetaWave` spinner (7 frames at 80 ms per frame).
pub const BETA_WAVE: Preset = Preset::new(
    "BetaWave",
    &[
        "ρββββββ",
        "βρβββββ",
        "ββρββββ",
        "βββρβββ",
        "ββββρββ",
        "βββββρβ",
        "ββββββρ",
    ],
    Duration::from_millis(80),
);

/// The `FingerDance` spinner (6 frames at 160 ms per frame).
pub const FINGER_DANCE: Preset = Preset::new(
    "FingerDance",
    &["🤘 ", "🤟 ", "🖖 ", "✋ ", "🤚 ", "👆 "],
    Duration::from_millis(160),
);

/// The `FistBump` spinner (7 frames at 80 ms per frame).
pub const FIST_BUMP: Preset = Preset::new(
    "FistBump",
    &[
        "🤜　　　　🤛 ",
        "🤜　　　　🤛 ",
        "🤜　　　　🤛 ",
        "　🤜　　🤛　 ",
        "　　🤜🤛　　 ",
        "　🤜✨🤛　　 ",
        "🤜　✨　🤛　 ",
    ],
    Duration::from_millis(80),
);

/// The `SoccerHeader` spinner (12 frames at 80 ms per frame).
pub const SOCCER_HEADER: Preset = Preset::new(
    "SoccerHeader",
    &[
        " 🧑⚽️       🧑 ",
        "🧑  ⚽️      🧑 ",
        "🧑   ⚽️     🧑 ",
        "🧑    ⚽️    🧑 ",
        "🧑     ⚽️   🧑 ",
        "🧑      ⚽️  🧑 ",
        "🧑       ⚽️🧑  ",
        "🧑      ⚽️  🧑 ",
        "🧑     ⚽️   🧑 ",
        "🧑    ⚽️    🧑 ",
        "🧑   ⚽️     🧑 ",
        "🧑  ⚽️      🧑 ",
    ],
    Duration::from_millis(80),
);

/// The `Mindblown` spinner (14 frames at 160 ms per frame).
pub const MINDBLOWN: Preset = Preset::new(
    "Mindblown",
    &[
        "😐 ", "😐 ", "😮 ", "😮 ", "😦 ", "😦 ", "😧 ", "😧 ", "🤯 ", "💥 ", "✨ ", "　 ", "　 ",
        "　 ",
    ],
    Duration::from_millis(160),
);

/// The `Speaker` spinner (4 frames at 160 ms per frame).
pub const SPEAKER: Preset = Preset::new(
    "Speaker",
    &["🔈 ", "🔉 ", "🔊 ", "🔉 "],
    Duration::from_millis(160),
);

/// The `OrangePulse` spinner (5 frames at 100 ms per frame).
pub const ORANGE_PULSE: Preset = Preset::new(
    "OrangePulse",
    &["🔸 ", "🔶 ", "🟠 ", "🟠 ", "🔶 "],
    Duration::from_millis(100),
);

/// The `BluePulse` spinner (5 frames at 100 ms per frame).
pub const BLUE_PULSE: Preset = Preset::new(
    "BluePulse",
    &["🔹 ", "🔷 ", "🔵 ", "🔵 ", "🔷 "],
    Duration::from_millis(100),
);

/// The `OrangeBluePulse` spinner (10 frames at 100 ms per frame).
pub const ORANGE_BLUE_PULSE: Preset = Preset::new(
    "OrangeBluePulse",
    &[
        "🔸 ", "🔶 ", "🟠 ", "🟠 ", "🔶 ", "🔹 ", "🔷 ", "🔵 ", "🔵 ", "🔷 ",
    ],
    Duration::from_millis(100),
);

/// The `TimeTravel` spinner (12 frames at 100 ms per frame).
pub const TIME_TRAVEL: Preset = Preset::new(
    "TimeTravel",
    &[
        "🕛 ", "🕚 ", "🕙 ", "🕘 ", "🕗 ", "🕖 ", "🕕 ", "🕔 ", "🕓 ", "🕒 ", "🕑 ", "🕐 ",
    ],
    Duration::from_millis(100),
);

/// The `Aesthetic` spinner (8 frames at 80 ms per frame).
pub const AESTHETIC: Preset = Preset::new(
    "Aesthetic",
    &[
        "▰▱▱▱▱▱▱",
        "▰▰▱▱▱▱▱",
        "▰▰▰▱▱▱▱",
        "▰▰▰▰▱▱▱",
        "▰▰▰▰▰▱▱",
        "▰▰▰▰▰▰▱",
        "▰▰▰▰▰▰▰",
        "▰▱▱▱▱▱▱",
    ],
    Duration::from_millis(80),
);

/// Every preset in this source catalog, in its original order.
pub const ALL: &[Preset] = &[
    DOTS,
    DOTS_2,
    DOTS_3,
    DOTS_4,
    DOTS_5,
    DOTS_6,
    DOTS_7,
    DOTS_8,
    DOTS_9,
    DOTS_10,
    DOTS_11,
    DOTS_12,
    DOTS_8_BIT,
    LINE,
    LINE_2,
    PIPE,
    SIMPLE_DOTS,
    SIMPLE_DOTS_SCROLLING,
    STAR,
    STAR_2,
    FLIP,
    HAMBURGER,
    GROW_VERTICAL,
    GROW_HORIZONTAL,
    BALLOON,
    BALLOON_2,
    NOISE,
    BOUNCE,
    BOX_BOUNCE,
    BOX_BOUNCE_2,
    TRIANGLE,
    ARC,
    CIRCLE,
    SQUARE_CORNERS,
    CIRCLE_QUARTERS,
    CIRCLE_HALVES,
    SQUISH,
    TOGGLE,
    TOGGLE_2,
    TOGGLE_3,
    TOGGLE_4,
    TOGGLE_5,
    TOGGLE_6,
    TOGGLE_7,
    TOGGLE_8,
    TOGGLE_9,
    TOGGLE_10,
    TOGGLE_11,
    TOGGLE_12,
    TOGGLE_13,
    ARROW,
    ARROW_2,
    ARROW_3,
    BOUNCING_BAR,
    BOUNCING_BALL,
    SMILEY,
    MONKEY,
    HEARTS,
    CLOCK,
    EARTH,
    MATERIAL,
    MOON,
    RUNNER,
    PONG,
    SHARK,
    DQPB,
    WEATHER,
    CHRISTMAS,
    GRENADE,
    POINT,
    LAYER,
    BETA_WAVE,
    FINGER_DANCE,
    FIST_BUMP,
    SOCCER_HEADER,
    MINDBLOWN,
    SPEAKER,
    ORANGE_PULSE,
    BLUE_PULSE,
    ORANGE_BLUE_PULSE,
    TIME_TRAVEL,
    AESTHETIC,
];

/// Finds a preset by its original, case-sensitive name.
#[must_use]
pub fn find(name: &str) -> Option<Preset> {
    ALL.iter().copied().find(|preset| preset.name() == name)
}
