use std::fmt;

use crate::{プロセス番号, ログの起動Kind, 地域の時刻};

// @purpose 名前の時刻は地域の時刻なので、時差の違う名前(古い協定世界時の名前を含む)どうしは文字列の順が起動の順と合わない。そのため起動の経過秒を先に比べる。
/// @explain @contract 起動を区別する拡張子の手前の名前。連番は同じ秒に同じプロセス番号が再使用された場合だけ付く。並べると起動した瞬間の順になる。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct 起動ごとのログ名 {
    起動の経過秒: u64,
    名前: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ログ名の先頭<'a>(&'a str);

impl<'a> ログ名の先頭<'a> {
    pub(crate) fn 文字列(self) -> &'a str {
        self.0
    }
}

impl 起動ごとのログ名 {
    pub(crate) const 衝突を避ける連番の上限: u32 = 1000;

    pub(crate) fn from起動(種類: ログの起動Kind, 時刻: &地域の時刻, プロセス番号: プロセス番号) -> Self {
        Self {
            起動の経過秒: 時刻.経過秒(),
            名前: format!("{}_{}_{プロセス番号}", 種類.文字列(), 時刻.名前の文字列()),
        }
    }

    #[must_use]
    pub(crate) fn with連番(&self, 連番: u32) -> Self {
        if 連番 == 1 {
            self.clone()
        } else {
            Self {
                起動の経過秒: self.起動の経過秒,
                名前: format!("{}-{連番}", self.名前),
            }
        }
    }

    // @purpose 時刻と番号にはアンダースコアが無いので、右から区切ればログ名の先頭の中のアンダースコアを分けずに済む。
    pub(crate) fn from既存ファイルの名前(名前: &str) -> Option<(ログ名の先頭<'_>, Self)> {
        let 名前 = 名前.strip_suffix(".panic").unwrap_or(名前).strip_suffix(".log")?;
        let (先頭と時刻, 番号) = 名前.rsplit_once('_')?;
        let (先頭の文字列, 時刻) = 先頭と時刻.rsplit_once('_')?;
        if 先頭の文字列.is_empty() {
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
        let 時刻 = 地域の時刻::parse名前の文字列(時刻)?;
        Some((
            ログ名の先頭(先頭の文字列),
            Self {
                起動の経過秒: 時刻.経過秒(),
                名前: 名前.to_string(),
            },
        ))
    }
}

impl fmt::Display for 起動ごとのログ名 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        書き先.write_str(&self.名前)
    }
}
