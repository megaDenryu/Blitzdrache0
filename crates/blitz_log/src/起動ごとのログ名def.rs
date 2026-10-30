use std::fmt;
use std::time::SystemTime;

use crate::{ログのwriteError, ログの起動Kind, 協定世界時の時刻};

/// 起動を区別する拡張子の手前の名前。連番は同じ秒に同じプロセス番号が再使用された場合だけ付く。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct 起動ごとのログ名(String);

impl 起動ごとのログ名 {
    pub(crate) const 衝突を避ける連番の上限: u32 = 1000;

    pub(crate) fn try_from起動(種類: Option<ログの起動Kind>, 時刻: SystemTime, プロセス番号: u32) -> Result<Self, ログのwriteError> {
        let 時刻 = 協定世界時の時刻::try_from時刻(時刻).map_err(ログのwriteError::時計)?.文字列();
        let 種類 = match 種類 {
            Some(種類) => 種類.文字列(),
            None => "起動の種類が未決",
        };
        Ok(Self(format!("{種類}_{時刻}_{プロセス番号}")))
    }

    #[must_use]
    pub(crate) fn with連番(&self, 連番: u32) -> Self {
        if 連番 == 1 { self.clone() } else { Self(format!("{}-{連番}", self.0)) }
    }

    // 削除の対象は、自分で生成する名前の形と、実在する暦の時刻だけに限る。
    pub(crate) fn from既存ファイルの名前(名前: &str, 種類: ログの起動Kind) -> Option<Self> {
        let 名前 = 名前.strip_suffix(".panic").unwrap_or(名前).strip_suffix(".log")?;
        let (前置き, 残り) = 名前.split_once('_')?;
        if 前置き != 種類.文字列() {
            return None;
        }
        let (時刻, 番号) = 残り.split_once('_')?;
        let (プロセス, 連番) = 番号.split_once('-').map_or((番号, None), |(番号, 連番)| (番号, Some(連番)));
        let プロセス番号 = プロセス.parse::<u32>().ok()?;
        if プロセス番号 == 0 || プロセス番号.to_string() != プロセス {
            return None;
        }
        if let Some(連番) = 連番 {
            let 数 = 連番.parse::<u32>().ok()?;
            if !(2..=Self::衝突を避ける連番の上限).contains(&数) || 数.to_string() != 連番 {
                return None;
            }
        }
        協定世界時の時刻::try_from文字列(時刻)?;
        Some(Self(名前.to_string()))
    }
}

impl fmt::Display for 起動ごとのログ名 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        書き先.write_str(&self.0)
    }
}
