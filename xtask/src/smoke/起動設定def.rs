//! 1ステージ分の起動条件。子プロセスへ渡すフレーム数・ステージが読むシーンと、各機能の有無を保持し、
//! ステージの入力と合わせて起動指定へ写す。シェーダーと実行時形式のパスを持たないのは、それらがステージごとに
//! 複製する`ステージの入力`の側にあるためである。実行環境の用意と起動は`run_stage`が担う。

use super::ステージが読むシーン::ステージが読むシーン;
use super::ステージの入力::ステージの入力;
use crate::acceptance::{アプリの起動指定, 描画フレーム数};

pub(super) struct 起動設定 {
    フレーム数: 描画フレーム数,
    シーン: ステージが読むシーン,
    照明を外すか: bool,
    粒子を使うか: bool,
    開発uiを出すか: bool,
    ポスト処理を外すか: bool,
    付ける布: 起動指定の布,
    検証計画: 起動指定の検証計画,
}

// 起動指定が付ける布。吊るし布とマントを同時に付ける指定は意味を持たないため、真偽値を並べず1つの選択にする。
#[derive(Clone, Copy, PartialEq, Eq)]
enum 起動指定の布 {
    付けない,
    吊るし布, // --cloth
    マント,   // --cloth-cape。キツネの世界だけが持つ、スキン済み頂点を追う布
}

/// 起動指定が直に選ぶ検証計画。2つ以上を同時に選ぶ指定は意味を持たないため、真偽値を並べず1つの選択にする。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum 起動指定の検証計画 {
    指定なし,
    ウィンドウ再構築,     // --window-rebuild。ポスト処理を有効に保ったままリサイズ・最小化・復帰を踏み、ピクセル判定を行わない
    描画束の往復,         // --bundle-roundtrip。起動時の描画束を外して0個で描き、載せ直して描き、また外して0個で描く
    シーンの矩形,         // --scene-rect。シーンを提示画像の中の矩形へ描き、原点を動かし、寸法を変える
    UIだけの描画との交互, // --ui-only-alternation。3Dの描画と、3Dを描かずにUIだけを描く描画を交互に行う
}

impl 起動設定 {
    pub(super) fn new(フレーム数: 描画フレーム数, シーン: ステージが読むシーン) -> Self {
        Self {
            フレーム数,
            シーン,
            照明を外すか: false,
            粒子を使うか: false,
            開発uiを出すか: false,
            ポスト処理を外すか: false,
            付ける布: 起動指定の布::付けない,
            検証計画: 起動指定の検証計画::指定なし,
        }
    }

    pub(super) fn 読むシーン(&self) -> &ステージが読むシーン {
        &self.シーン
    }

    pub(super) fn 照明を外す(mut self) -> Self {
        self.照明を外すか = true;
        self
    }
    pub(super) fn 粒子を使う(mut self) -> Self {
        self.粒子を使うか = true;
        self
    }
    pub(super) fn 開発uiを出す(mut self) -> Self {
        self.開発uiを出すか = true;
        self
    }
    pub(super) fn ポスト処理を外す(mut self) -> Self {
        self.ポスト処理を外すか = true;
        self
    }
    pub(super) fn 吊るし布を付ける(mut self) -> Self {
        self.付ける布 = 起動指定の布::吊るし布;
        self
    }
    pub(super) fn マントを付ける(mut self) -> Self {
        self.付ける布 = 起動指定の布::マント;
        self
    }
    /// 起動指定が直に選ぶ検証計画を選ばせる。後から選んだ計画が前の選択を置き換える。
    pub(super) fn with検証計画(mut self, 計画: 起動指定の検証計画) -> Self {
        self.検証計画 = 計画;
        self
    }

    /// 各機能の有無とステージの入力のシェーダーを起動指定へ写す。
    ///
    /// 厳密ピクセル判定を使うステージはポストを外し、期待値を明るさの圧縮導入前のまま保つ(判断39)。
    pub(super) fn 起動指定へ写す(&self, 入力: &ステージの入力) -> アプリの起動指定 {
        let 有無と文字列 = [
            (self.照明を外すか, "--unlit"),
            (self.粒子を使うか, "--particles"),
            (self.開発uiを出すか, "--dev-ui"),
            (self.ポスト処理を外すか, "--no-post"),
            (self.付ける布 == 起動指定の布::吊るし布, "--cloth"),
            (self.付ける布 == 起動指定の布::マント, "--cloth-cape"),
            (self.検証計画 == 起動指定の検証計画::ウィンドウ再構築, "--window-rebuild"),
            (self.検証計画 == 起動指定の検証計画::描画束の往復, "--bundle-roundtrip"),
            (self.検証計画 == 起動指定の検証計画::シーンの矩形, "--scene-rect"),
            (self.検証計画 == 起動指定の検証計画::UIだけの描画との交互, "--ui-only-alternation"),
        ];
        有無と文字列.into_iter().filter(|(有るか, _)| *有るか).fold(self.基本の指定(入力), |指定, (_, 文字列)| 指定.選択肢を足す(文字列))
    }

    fn 基本の指定(&self, 入力: &ステージの入力) -> アプリの起動指定 {
        アプリの起動指定::fromシーンと枚数(self.シーン.名前(), self.フレーム数).ファイルを値に持つ選択肢を足す("--shader-source", 入力.シェーダーの入口())
    }
}
