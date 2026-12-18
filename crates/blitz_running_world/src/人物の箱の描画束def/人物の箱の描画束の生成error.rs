//! @contract @explain 人物の箱の描画束を人物の名簿と台本の差し替えの準備から組むときの失敗。どれも、レンダラーにも描画束の台帳にも触る前に起きる。

use blitz_render::レンダラーError;
use blitz_scene_conversion::描画入力の変換Error;

#[derive(Debug, thiserror::Error)]
pub enum 人物の箱の描画束の生成Error {
    #[error("人物の箱のシーンを描画入力へ写せない: {0}")]
    描画入力へ写せない(#[from] 描画入力の変換Error),
    /// @explain 世界実行が答えた動く個体の宣言を、箱の描画入力が受け入れない。
    #[error("人物の箱の動く個体を宣言できない: {0}")]
    動く個体を宣言できない(#[from] レンダラーError),
}
