use super::再描画の要求;

/// 1回の描画でUIが作ったUI描画データと、UIが求めた次の再描画。画面が無い指定では描画データを持たず、再描画も求めない。
pub struct UIの描画成果 {
    描画データ: Option<blitz_render::UI描画データ>,
    再描画の要求: 再描画の要求,
}

impl UIの描画成果 {
    pub(super) fn 生成する(描画データ: Option<blitz_render::UI描画データ>, 再描画の要求: 再描画の要求) -> Self {
        Self { 描画データ, 再描画の要求 }
    }

    /// UIがこの描画を受けて求めた再描画を返す。
    pub fn 再描画の要求(&self) -> 再描画の要求 {
        self.再描画の要求
    }

    /// 成果を消費してUI描画データを受け取る。画面が無い指定ではNoneを返す。
    pub fn ui描画データを引き取る(self) -> Option<blitz_render::UI描画データ> {
        self.描画データ
    }
}
