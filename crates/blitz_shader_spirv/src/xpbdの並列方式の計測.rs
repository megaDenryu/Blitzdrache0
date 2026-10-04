//! XPBDの並列方式の計測に使うコンピュートのSPIR-V。
//! 参照: `crates/blitz_shader_spirv/埋め込みシェーダーの対応表.rs`が静的値の名前・型・出力名・説明を定める。

include!(concat!(env!("OUT_DIR"), "/xpbdの並列方式の計測の静的値.rs"));
