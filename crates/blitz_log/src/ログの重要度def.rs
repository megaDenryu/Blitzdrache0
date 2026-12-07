/// ログ1件ごとに書き手が付ける分類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ログの重要度 {
    /// できなかったこと。
    エラー,
    /// 続行するが、開発者が確かめる必要のあること。
    警告,
    /// 実行中の出来事。
    情報,
}

impl ログの重要度 {
    /// 保存する重要度だけを外部の分類から選ぶ。詳細なログは保存しない。
    pub fn from外部の重さ(重さ: log::Level) -> Option<Self> {
        match 重さ {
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
