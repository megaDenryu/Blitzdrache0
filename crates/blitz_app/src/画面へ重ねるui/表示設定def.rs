//! 開発パネルが編集し、ゲームが描画入力を組むときに読む、露出とアニメーションのブレンドの組。
//! 2つは常に一緒に起動指定から作られ、一緒に開発パネルへ渡り、一緒に編集の結果を受けるため、1つの値として持つ。

use super::表示設定の操作;

#[derive(Clone, Copy)]
pub(crate) struct 表示設定 {
    露出: blitz_appearance::露出倍率,
    ブレンド: crate::cli::アニメーションのブレンド係数,
}

impl 表示設定 {
    pub(crate) fn new(露出: blitz_appearance::露出倍率, ブレンド: crate::cli::アニメーションのブレンド係数) -> Self {
        Self { 露出, ブレンド }
    }

    /// 起動指定の露出とブレンドから作る。ゲームの描画入力はこの露出を見え方の基準露出として読む。
    pub(crate) fn from起動設定(起動設定: &crate::cli::起動設定) -> Self {
        Self::new(起動設定.露出, 起動設定.ブレンド)
    }

    pub(crate) fn 露出(&self) -> blitz_appearance::露出倍率 {
        self.露出
    }

    pub(crate) fn ブレンド(&self) -> crate::cli::アニメーションのブレンド係数 {
        self.ブレンド
    }

    // 開発パネルのスライダーが編集用の値を直接動かすため、可変参照を貸す。
    pub(super) fn 露出を借りる(&mut self) -> &mut blitz_appearance::露出倍率 {
        &mut self.露出
    }

    pub(super) fn ブレンドを借りる(&mut self) -> &mut crate::cli::アニメーションのブレンド係数 {
        &mut self.ブレンド
    }

    pub(crate) fn 適用する(&mut self, 操作: 表示設定の操作) {
        match 操作 {
            表示設定の操作::露出を書き換える(値) => self.露出 = 値,
            表示設定の操作::ブレンドを書き換える(値) => self.ブレンド = 値,
        }
    }
}
