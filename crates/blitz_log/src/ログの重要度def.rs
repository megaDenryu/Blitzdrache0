/// ログ1件ごとに書き手が付ける分類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ログの重要度 {
    /// できなかったこと。
    エラー,
    /// 処理は続行できるが、確認が必要な状態。
    警告,
    /// 実行中の出来事。
    情報,
}

impl ログの重要度 {
    /// 外部クレート（log）のレベルから、保存対象の重要度へ変換する。Debug と Trace は対象外とする。
    pub fn from外部の重要度(レベル: log::Level) -> Option<Self> {
        match レベル {
            log::Level::Error => Some(Self::エラー),
            log::Level::Warn => Some(Self::警告),
            log::Level::Info => Some(Self::情報),
            log::Level::Debug | log::Level::Trace => None,
        }
    }
}

impl std::fmt::Display for ログの重要度 {
    fn fmt(&self, 書き先: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        書き先.write_str(match self {
            Self::エラー => "エラー",
            Self::警告 => "警告",
            Self::情報 => "情報",
        })
    }
}
