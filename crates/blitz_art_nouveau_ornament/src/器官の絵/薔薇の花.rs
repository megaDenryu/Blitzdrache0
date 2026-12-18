//! @explain 薔薇の花の絵。

#[path = "薔薇の花/蕾.rs"]
mod 蕾;
#[path = "薔薇の花/薔薇の花def.rs"]
mod 薔薇の花def;
#[path = "薔薇の花/開いた花.rs"]
mod 開いた花;

pub use 薔薇の花def::薔薇の花;

use crate::色::色;

const 淡い桃: 色 = 色::from16進(0xf4d8c8);
const 桃: 色 = 色::from16進(0xde9c88);
const 濃い桃: 色 = 色::from16進(0xb06150);
const 芯の紅: 色 = 色::from16進(0x7e3b33);
