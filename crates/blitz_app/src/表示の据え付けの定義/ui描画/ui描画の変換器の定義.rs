//! eguiの1回の実行から、レンダラーへ送るUI描画データとUIテクスチャの更新の列までを、ウインドウにもGPUにも触らずに作る変換器。
//! winitから入力を取り出すこと・OSへの出力を反映すること・更新の列をレンダラーへ反映することは、呼び出し側(`UI描画の入力と変換`)が受け持つ。
//! 境界をGPUの手前に置くのは、基準値の試験が本番と同じ変換を、固定した入力と固定した画面で通せるようにするためである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断12」。

use super::mesh_convert;
use super::texture_mirror::テクスチャミラー;
use super::texture_sync::UIテクスチャの更新;

/// eguiの`Context`を受けて1回ぶんの画面を描く、呼び出し側が実装するトレイト。描くものが無いかの判定は呼び出し側が変換器を呼ぶ前に行う。
pub trait UIへ描く画面 {
    /// eguiが1回の実行の中で複数回呼ぶことがあるため、呼ばれるたびに同じ画面を描く。
    fn uiを描く(&mut self, コンテキスト: &egui::Context);
}

pub(crate) struct UI描画の変換器 {
    コンテキスト: egui::Context,
    ミラー: テクスチャミラー,
}

pub(crate) struct UI描画の変換の成果 {
    pub(super) osへの出力: egui::PlatformOutput,
    pub(super) テクスチャの更新一覧: Vec<UIテクスチャの更新>, // eguiの差分の並びのまま、登録を先に削除を後に並べる
    pub(super) ui描画データ: blitz_render::UI描画データ,
    pub(super) 再描画までの待ち時間: std::time::Duration, // eguiの約束のまま。Duration::MAXが要求なし、ゼロが直ちにを表す
}

impl UI描画の変換器 {
    pub(super) fn eguiの本体を見る(&self) -> &egui::Context {
        &self.コンテキスト
    }

    /// フォントとテーマは、呼び出し側が渡す前の`コンテキスト`へ設定しておく。
    pub(crate) fn 生成する(コンテキスト: egui::Context) -> Self {
        Self {
            コンテキスト,
            ミラー: テクスチャミラー::生成する(),
        }
    }

    /// 入力を値で受けてeguiを1回実行する。描くものが無いフレームで入力を取り出さないことは、呼び出し側が変換器を呼ぶ前に判定して守る(判断34)。
    pub(super) fn 画面を描いて変換する(&mut self, 画面: &mut (impl UIへ描く画面 + ?Sized), 入力: egui::RawInput) -> Result<UI描画の変換の成果, blitz_render::UIテクスチャ素材エラー> {
        let 出力 = self.コンテキスト.run(入力, |コンテキスト| 画面.uiを描く(コンテキスト));
        let テクスチャの更新一覧 = self.ミラー.差分を反映して更新の列を作る(&出力.textures_delta)?;
        let 図形一覧 = self.コンテキスト.tessellate(出力.shapes, 出力.pixels_per_point);
        Ok(UI描画の変換の成果 {
            再描画までの待ち時間: 出力.viewport_output.get(&egui::ViewportId::ROOT).map_or(std::time::Duration::MAX, |出力| 出力.repaint_delay),
            osへの出力: 出力.platform_output,
            テクスチャの更新一覧,
            ui描画データ: mesh_convert::図形一覧をui描画データへ変換する(&図形一覧, 出力.pixels_per_point),
        })
    }
}
