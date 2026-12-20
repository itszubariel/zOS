pub const BINS: &[(&str, &[u8])] = &[
    ("hello", include_bytes!("../../../user/bin/hello")),
    ("echo", include_bytes!("../../../user/bin/echo")),
    ("cat", include_bytes!("../../../user/bin/cat")),
    ("ls", include_bytes!("../../../user/bin/ls")),
    ("wc", include_bytes!("../../../user/bin/wc")),
    ("counter", include_bytes!("../../../user/bin/counter")),
    ("spin", include_bytes!("../../../user/bin/spin")),
    ("segv", include_bytes!("../../../user/bin/segv")),
    ("zcalc", include_bytes!("../../../user/bin/zcalc")),
];
