use std::fmt;
use std::time::SystemTime;

use crate::{プロセス番号, ログのwriteError, ログの起動Kind, 協定世界時の時刻};

/// 起動を区別する拡張子の手前の名前。連番は同じ秒に同じプロセス番号が再使用された場合だけ付く。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct 起動ごとのログ名(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ログ名の先頭の表記<'a>(&'a str);

impl ログ名の先頭の表記<'_> {
    pub(crate) fn 同じ表記の起動名(&self, ファイル名: &str) -> Option<起動ごとのログ名> {
        let (表記, 起動名) = 起動ごとのログ名::from既存ファイルの名前(ファイル名)?;
        (*self == 表記).then_some(起動名)
    }
}

impl 起動ごとのログ名 {
    pub(crate) const 衝突を避ける連番の上限: u32 = 1000;

    pub(crate) fn try_from起動(種類: ログの起動Kind, 時刻: SystemTime, プロセス番号: プロセス番号) -> Result<Self, ログのwriteError> {
        let 時刻 = 協定世界時の時刻::try_from時刻(時刻).map_err(ログのwriteError::時計)?.文字列();
        let 種類 = 種類.文字列();
        Ok(Self(format!("{種類}_{時刻}_{プロセス番号}")))
    }

    #[must_use]
    pub(crate) fn with連番(&self, 連番: u32) -> Self {
        if 連番 == 1 { self.clone() } else { Self(format!("{}-{連番}", self.0)) }
    }

    // 時刻と番号にはアンダースコアが無いので、右から分ければ表記に含まれるアンダースコアが残る。
    pub(crate) fn from既存ファイルの名前(名前: &str) -> Option<(ログ名の先頭の表記<'_>, Self)> {
        let 名前 = 名前.strip_suffix(".panic").unwrap_or(名前).strip_suffix(".log")?;
        let (表記と時刻, 番号) = 名前.rsplit_once('_')?;
        let (表記, 時刻) = 表記と時刻.rsplit_once('_')?;
        if 表記.is_empty() {
            return None;
        }
        let (プロセス, 連番) = 番号.split_once('-').map_or((番号, None), |(番号, 連番)| (番号, Some(連番)));
        プロセス番号::parse文字列(プロセス)?;
        if let Some(連番) = 連番 {
            let 数 = 連番.parse::<u32>().ok()?;
            if !(2..=Self::衝突を避ける連番の上限).contains(&数) || 数.to_string() != 連番 {
                return None;
            }
        }
        協定世界時の時刻::parse文字列(時刻)?;
        Some((ログ名の先頭の表記(表記), Self(名前.to_string())))
    }
}

impl fmt::Display for 起動ごとのログ名 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        書き先.write_str(&self.0)
    }
}

#[cfg(test)]
#[path = "起動ごとのログ名def/起動ごとのログ名足場tests.rs"]
mod 起動ごとのログ名足場tests;
