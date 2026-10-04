//! 遠方環境から派生表現を作る3本のコンピュートのSPIR-V。
//! 参照: `crates/blitz_shader_spirv/埋め込みシェーダーの対応表.rs`が静的値の名前・型・出力名・説明を定める。

include!(concat!(env!("OUT_DIR"), "/派生表現の静的値.rs"));
