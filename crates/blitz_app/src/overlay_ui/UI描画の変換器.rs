//! eguiの1回の実行から、レンダラーへ送るUI描画データとUIテクスチャの更新の列までを、ウインドウにもGPUにも触らずに作る変換器。
//! winitから入力を取り出すこと・OSへの出力を反映すること・更新の列をレンダラーへ反映することは、呼び出し側(`画面へ重ねるUI`)が受け持つ。
//! 境界をGPUの手前に置くのは、基準値の試験が本番と同じ変換を、固定した入力と固定した画面で通せるようにするためである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断12」。

use super::mesh_convert;
use super::texture_mirror::テクスチャミラー;
use super::texture_sync::UIテクスチャの更新;

/// eguiの`Context`を受けて1回ぶんの画面を描く、呼び出し側が実装するトレイト。
pub(super) trait UIへ描く画面 {
    /// 真なら、変換器はeguiを1度も実行しない(判断34)。
    fn 描くものが無いか(&self) -> bool;
    /// eguiが1回の実行の中で複数回呼ぶことがあるため、呼ばれるたびに同じ画面を描く。
    fn UIを描く(&mut self, コンテキスト: &egui::Context);
}

pub(super) struct UI描画の変換器 {
    コンテキスト: egui::Context,
    ミラー: テクスチャミラー,
}

pub(super) struct UI描画の変換の成果 {
    pub(super) OSへの出力: egui::PlatformOutput,
    pub(super) テクスチャの更新一覧: Vec<UIテクスチャの更新>, // eguiの差分の並びのまま、登録を先に削除を後に並べる
    pub(super) UI描画データ: blitz_render::UI描画データ,
}

impl UI描画の変換器 {
    /// フォントとテーマは、呼び出し側が渡す前の`コンテキスト`へ設定しておく。
    pub(super) fn 生成する(コンテキスト: egui::Context) -> Self {
        Self {
            コンテキスト,
            ミラー: テクスチャミラー::生成する(),
        }
    }

    /// 描くものが無い画面ではeguiを実行せず、`入力を取り出す`も呼ばずに`None`を返す。
    /// 入力を値でなく取り出す関数で受けるのは、描くものが無いフレームにwinitが溜めた入力を取り出させないためである。
    pub(super) fn 画面を描いて変換する(&mut self, 画面: &mut impl UIへ描く画面, 入力を取り出す: impl FnOnce() -> egui::RawInput) -> Result<Option<UI描画の変換の成果>, blitz_render::UIテクスチャ素材エラー> {
        if 画面.描くものが無いか() {
            return Ok(None);
        }
        let 出力 = self.コンテキスト.run(入力を取り出す(), |コンテキスト| 画面.UIを描く(コンテキスト));
        let テクスチャの更新一覧 = self.ミラー.差分を反映して更新の列を作る(&出力.textures_delta)?;
        let 図形一覧 = self.コンテキスト.tessellate(出力.shapes, 出力.pixels_per_point);
        Ok(Some(UI描画の変換の成果 {
            OSへの出力: 出力.platform_output,
            テクスチャの更新一覧,
            UI描画データ: mesh_convert::図形一覧をui描画データへ変換する(&図形一覧, 出力.pixels_per_point),
        }))
    }
}
