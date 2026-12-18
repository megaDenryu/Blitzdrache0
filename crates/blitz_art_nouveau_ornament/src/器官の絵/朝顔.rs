//! @explain 朝顔の花と葉の絵と柄の定義。

#[path = "朝顔/朝顔の花def.rs"]
mod 朝顔の花def;
#[path = "朝顔/朝顔の葉def.rs"]
mod 朝顔の葉def;
#[path = "朝顔/柄.rs"]
mod 柄;
#[path = "朝顔/蕾.rs"]
mod 蕾;
#[path = "朝顔/開いた花.rs"]
mod 開いた花;

pub use 朝顔の花def::朝顔の花;
pub use 朝顔の葉def::朝顔の葉;
pub use 柄::{朝顔の花の定義, 朝顔の花の柄, 朝顔の花の柄の出し方, 朝顔の葉の定義, 朝顔の葉の柄, 朝顔の葉の柄の出し方, 茎に付く朝顔の花の柄, 茎に付く朝顔の葉の柄};

use crate::色::色;

const 淡い藍: 色 = 色::from16進(0xb5c1e0);
const 藍: 色 = 色::from16進(0x6f80b8);
const 濃い藍: 色 = 色::from16進(0x3f4f86);
