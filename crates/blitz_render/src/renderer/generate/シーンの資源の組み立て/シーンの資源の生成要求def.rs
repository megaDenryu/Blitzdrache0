//! @explain シーンの側に依らない資源の生成後に実行する、シーンを描く資源の生成に必要な借用値をまとめる。

use crate::renderer::ウインドウの描画先def::ウインドウの描画先;
use crate::renderer::装置と転送環境def::装置と転送環境;
use crate::renderer::{レンダラーの生成条件, 簡単な描き方の有無};
use crate::shader_bundle::シェーダー束;
#[cfg(feature = "重ね描き")]
use crate::シェーダーの組::シェーダー;
use crate::粒子素材def::粒子素材;

/// @explain @contract シーンの側に依らない資源の生成後に実行する、シーンを描く資源の生成に必要な借用値の集まり。
///
/// `生成条件`は見え方から決まる7つの値(`レンダラーの生成条件`が持つ)を1つの値のまま持ち、資源を組む工程がそれぞれ要る値をメソッドで読む。
/// 7つをばらして持たないのは、空中遠近合成の有無のように1つの値から決まる選択を、この値の中で別のコピーとして重複して持たないためである。
/// 自動露出の設定はポスト処理を組む構成でだけ資源になり、局所可視性の描画設定と時間再構成の描画設定は、方式に関わらず対応する資源を作るために渡す。
pub(in crate::renderer::generate) struct シーンの資源の生成要求<'a> {
    pub(in crate::renderer::generate) 装置と転送環境: 装置と転送環境<'a>,                 // 資源を確保し、点光源の影のレイアウトを整え、粒子の材料を送る
    pub(in crate::renderer::generate) メインのウインドウの描画先: &'a ウインドウの描画先, // 色の形式と最初の寸法を読む
    pub(in crate::renderer::generate) シェーダー: &'a シェーダー束,
    pub(in crate::renderer::generate) 粒子素材: Option<&'a 粒子素材>,
    pub(in crate::renderer::generate) 生成条件: レンダラーの生成条件,
    pub(in crate::renderer::generate) 簡単な描き方: 簡単な描き方の有無, // ゲームから決まる指定であり、見え方から決まる生成条件には入れない
    #[cfg(feature = "重ね描き")]
    pub(in crate::renderer::generate) 重ね描きのシェーダー: Option<&'a シェーダー>, // レンダラーの作り方が重ね描きを使うと指定したときだけ値を持つ
}
