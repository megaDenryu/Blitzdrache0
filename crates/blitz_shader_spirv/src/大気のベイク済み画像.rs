//! 大気のベイク済み画像を焼く4本のコンピュートのSPIR-V。
//! 参照: `crates/blitz_shader_spirv/埋め込みシェーダーの対応表.rs`が静的値の名前・型・出力名・説明を定める。

include!(concat!(env!("OUT_DIR"), "/大気のベイク済み画像の静的値.rs"));
