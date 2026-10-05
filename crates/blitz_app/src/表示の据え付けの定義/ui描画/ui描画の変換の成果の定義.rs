use super::super::{UIの描画成果, 再描画の要求, 画面の応答};
use super::uiテクスチャの更新の定義::UIテクスチャの更新;

/// GPUへ反映する前のUI描画データ、画像の更新、OSへの出力、再描画の要求、最後の画面の応答。
// OSへの出力はUIの入力と変換がウインドウへ反映して取り出し、UIテクスチャの更新は表示の据え付けがレンダラーへ反映して取り出す。
pub struct UI描画の変換の成果<操作> {
    pub(super) osへの出力: egui::PlatformOutput,
    pub(super) テクスチャの更新一覧: Vec<UIテクスチャの更新>,
    pub(super) ui描画データ: blitz_render::UI描画データ,
    pub(super) 再描画の要求: 再描画の要求,
    pub(super) 画面の応答: 画面の応答<操作>,
}

// 観測の2メソッドは試験だけが使う。この部分木はまだ実行ファイルのクレートの中にあるため試験のビルドに限り、手順(7)で共有のクレートへ移すとき通常の公開項目にする。
impl<操作> UI描画の変換の成果<操作> {
    // OSへの出力をウインドウへ反映するために取り出し、成果には空の出力を残す。
    pub(super) fn osへの出力を引き取る(&mut self) -> egui::PlatformOutput {
        std::mem::take(&mut self.osへの出力)
    }

    // UIテクスチャの更新をレンダラーへ反映するために取り出し、成果には空の列を残す。
    pub(in super::super) fn テクスチャの更新一覧を引き取る(&mut self) -> Vec<UIテクスチャの更新> {
        std::mem::take(&mut self.テクスチャの更新一覧)
    }

    // 反映の後に残った描画データ・再描画の要求・画面の応答を、呼び出し側へ返す組にする。
    pub(in super::super) fn uiの描画成果にする(self) -> UIの描画成果<操作> {
        UIの描画成果::生成する(self.ui描画データ, self.再描画の要求, self.画面の応答)
    }

    /// GPUへ送る前の描画データを観測する。
    #[cfg(test)]
    pub fn ui描画データを見る(&self) -> &blitz_render::UI描画データ {
        &self.ui描画データ
    }

    /// eguiの差分の順序のまま登録を先、削除を後に並べた更新を観測する。
    #[cfg(test)]
    pub fn テクスチャの更新を見る(&self) -> &[UIテクスチャの更新] {
        &self.テクスチャの更新一覧
    }

    /// 変換の成果を消費して最後の画面の応答を渡す。
    pub fn 画面の応答を引き取る(self) -> 画面の応答<操作> {
        self.画面の応答
    }
}
