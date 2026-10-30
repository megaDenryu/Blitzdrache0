/// ログのファイルの寿命を別々に数える起動の種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ログの起動Kind {
    /// 人が編集する起動。
    編集,
    /// ウィンドウを作らない起動。
    画面なし,
    /// 決まった回数だけ画面を描いて合否を返す起動。
    画面の自動テスト,
    /// シーンビュー4つのGPU時間を計測する起動。
    GPU時間の計測,
}

impl ログの起動Kind {
    pub(crate) fn iter全種類() -> impl Iterator<Item = Self> {
        std::iter::successors(Some(Self::編集), |種類| match 種類 {
            Self::編集 => Some(Self::画面なし),
            Self::画面なし => Some(Self::画面の自動テスト),
            Self::画面の自動テスト => Some(Self::GPU時間の計測),
            Self::GPU時間の計測 => None,
        })
    }

    /// ファイル名の先頭に使う表記。
    pub const fn 文字列(self) -> &'static str {
        match self {
            Self::編集 => "編集",
            Self::画面なし => "画面なし",
            Self::画面の自動テスト => "画面の自動テスト",
            Self::GPU時間の計測 => "GPU時間の計測",
        }
    }
}
