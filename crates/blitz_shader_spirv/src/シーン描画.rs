//! シーン描画の頂点段1本と、照明問い合わせ契約と材質変種の組ごとの画素段4本のSPIR-V。
//! 参照: `crates/blitz_shader_spirv/埋め込みシェーダーの対応表.rs`が静的値の名前・型・出力名・説明を定める。

include!(concat!(env!("OUT_DIR"), "/シーン描画の静的値.rs"));
