use std::fmt;
use std::time::SystemTime;

use crate::{ログの書き込みError, ログの起動Kind, 協定世界時の時刻};

/// 起動を区別する拡張子の手前の名前。連番は同じ秒に同じプロセス番号が再使用された場合だけ付く。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct 起動ごとのログ名(String);

impl 起動ごとのログ名 {
    pub(crate) fn try_from起動(種類: ログの起動Kind, 時刻: SystemTime) -> Result<Self, ログの書き込みError> {
        let 経過 = 時刻.duration_since(std::time::UNIX_EPOCH).map_err(ログの書き込みError::時計)?;
        let 時刻 = 協定世界時の時刻::from経過秒(経過.as_secs()).文字列();
        Ok(Self(format!("{}_{時刻}_{}", 種類.文字列(), std::process::id())))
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
            if 数 < 2 || 数.to_string() != 連番 {
                return None;
            }
        }
        if !正しいログの時刻か(時刻) {
            return None;
        }
        Some(Self(名前.to_string()))
    }
}

impl fmt::Display for 起動ごとのログ名 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        書き先.write_str(&self.0)
    }
}

fn 正しいログの時刻か(文字列: &str) -> bool {
    let 字 = 文字列.as_bytes();
    if 字.len() != 15 || 字[8] != b'-' || !字.iter().enumerate().all(|(位置, 字)| 位置 == 8 || 字.is_ascii_digit()) {
        return false;
    }
    let 数 = |開始, 終わり| 文字列.get(開始..終わり).and_then(|部分| 部分.parse::<u32>().ok());
    let (Some(年), Some(月), Some(日), Some(時), Some(分), Some(秒)) = (数(0, 4), 数(4, 6), 数(6, 8), 数(9, 11), 数(11, 13), 数(13, 15)) else {
        return false;
    };
    let 月の日数 = match 月 {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if 年.is_multiple_of(4) && (!年.is_multiple_of(100) || 年.is_multiple_of(400)) => 29,
        2 => 28,
        _ => return false,
    };
    年 >= 1970 && (1..=月の日数).contains(&日) && 時 < 24 && 分 < 60 && 秒 < 60
}
