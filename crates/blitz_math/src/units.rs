//! 単位型: 長さ・面積・時間・角度・速度・質量・慣性と逆慣性・力と衝撃の大きさを型で区別し、次元の合わない演算を防ぐ。
//! 参照: `_doc/計画/ユビキタス言語/共通/数学DDD/確定した語.md`「単位型」。

#[path = "units/kilogram.rs"]
mod kilogram;
#[path = "units/meter.rs"]
mod meter;
#[path = "units/narrowing.rs"]
mod narrowing;
#[path = "units/newton.rs"]
mod newton;
#[path = "units/radian.rs"]
mod radian;
#[path = "units/second.rs"]
mod second;
#[path = "units/キログラムメートルdef.rs"]
mod キログラムメートルdef;
#[path = "units/キログラム平方メートルdef.rs"]
mod キログラム平方メートルdef;
#[path = "units/ニュートンメートルdef.rs"]
mod ニュートンメートルdef;
#[path = "units/ニュートンメートル秒def.rs"]
mod ニュートンメートル秒def;
#[path = "units/ニュートン秒def.rs"]
mod ニュートン秒def;
#[cfg(test)]
#[path = "units/メートルtests.rs"]
mod メートルtests;
#[path = "units/メートル毎秒def.rs"]
mod メートル毎秒def;
#[path = "units/メートル毎秒毎秒def.rs"]
mod メートル毎秒毎秒def;
#[path = "units/ラジアン毎秒def.rs"]
mod ラジアン毎秒def;
#[cfg(test)]
#[path = "units/単位の算術tests.rs"]
mod 単位の算術tests;
#[path = "units/単位の量の生成errordef.rs"]
mod 単位の量の生成errordef;
#[path = "units/単位変換errordef.rs"]
mod 単位変換errordef;
#[path = "units/大域メートルdef.rs"]
mod 大域メートルdef;
#[path = "units/大域秒def.rs"]
mod 大域秒def;
#[path = "units/平方メートルdef.rs"]
mod 平方メートルdef;
#[path = "units/符号付き逆キログラムdef.rs"]
mod 符号付き逆キログラムdef;
#[path = "units/質量の生成errordef.rs"]
mod 質量の生成errordef;
#[path = "units/逆キログラムdef.rs"]
mod 逆キログラムdef;
#[path = "units/逆キログラム平方メートルdef.rs"]
mod 逆キログラム平方メートルdef;
#[path = "units/逆メートルdef.rs"]
mod 逆メートルdef;

pub use kilogram::キログラム;
pub use meter::メートル;
pub use narrowing::try_to単精度の無次元量;
pub use newton::ニュートン;
pub use radian::ラジアン;
pub use second::秒;
pub use キログラムメートルdef::キログラムメートル;
pub use キログラム平方メートルdef::キログラム平方メートル;
pub use ニュートンメートルdef::ニュートンメートル;
pub use ニュートンメートル秒def::ニュートンメートル秒;
pub use ニュートン秒def::ニュートン秒;
pub use メートル毎秒def::メートル毎秒;
pub use メートル毎秒毎秒def::メートル毎秒毎秒;
pub use ラジアン毎秒def::ラジアン毎秒;
pub use 単位の量の生成errordef::単位の量の生成Error;
pub use 単位変換errordef::単位変換Error;
pub use 大域メートルdef::大域メートル;
pub use 大域秒def::大域秒;
pub use 平方メートルdef::平方メートル;
pub use 符号付き逆キログラムdef::符号付き逆キログラム;
pub use 質量の生成errordef::質量の生成Error;
pub use 逆キログラムdef::逆キログラム;
pub use 逆キログラム平方メートルdef::逆キログラム平方メートル;
pub use 逆メートルdef::逆メートル;
