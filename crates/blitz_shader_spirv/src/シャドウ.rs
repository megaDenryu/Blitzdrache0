//! 平行光源のシャドウマップを描く頂点段と画素段のSPIR-V。
//! 参照: `crates/blitz_shader_spirv/埋め込みシェーダーの対応表.rs`が静的値の名前・型・出力名・説明を定める。

include!(concat!(env!("OUT_DIR"), "/シャドウの静的値.rs"));
