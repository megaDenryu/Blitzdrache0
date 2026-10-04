//! eguiが出す開発用UIの描画の頂点段と画素段のSPIR-V。
//! 参照: `crates/blitz_shader_spirv/埋め込みシェーダーの対応表.rs`が静的値の名前・型・出力名・説明を定める。

include!(concat!(env!("OUT_DIR"), "/eguiの描画の静的値.rs"));
