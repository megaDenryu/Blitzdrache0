//! 布シミュレーションのコンピュートと、布の描画とシャドウのSPIR-V(判断54)。
//! 参照: `crates/blitz_shader_spirv/埋め込みシェーダーの対応表.rs`が静的値の名前・型・出力名・説明を定める。

include!(concat!(env!("OUT_DIR"), "/布の静的値.rs"));
