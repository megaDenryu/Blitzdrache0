//! 2つの内容ハッシュの表の食い違いを全部並べる工程。受け取るのは基準と候補の対応表、返すのは相対パスの昇順の食い違いの並びである。
//!
//! 片方にしか無いファイルと中身の違うファイルを選択肢で分けるのは、直す側が見る場所が違うためである。
//! 片方にしか無いファイルは焼く世界や出力の構成の食い違いであり、中身の違うファイルは焼いた値そのものの食い違いである。

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 内容ハッシュの食い違い {
    基準にしか無い { 相対パス: PathBuf },
    候補にしか無い { 相対パス: PathBuf },
    中身が違う { 相対パス: PathBuf, 基準の値: u64, 候補の値: u64 },
}

pub(super) fn 全部並べる(基準: &BTreeMap<PathBuf, u64>, 候補: &BTreeMap<PathBuf, u64>) -> Vec<内容ハッシュの食い違い> {
    let mut 並び = Vec::new();
    for (相対パス, 基準の値) in 基準 {
        match 候補.get(相対パス) {
            None => 並び.push(内容ハッシュの食い違い::基準にしか無い { 相対パス: 相対パス.clone() }),
            Some(候補の値) if 候補の値 != 基準の値 => 並び.push(内容ハッシュの食い違い::中身が違う {
                相対パス: 相対パス.clone(),
                基準の値: *基準の値,
                候補の値: *候補の値,
            }),
            Some(_) => {}
        }
    }
    for 相対パス in 候補.keys().filter(|相対パス| !基準.contains_key(*相対パス)) {
        並び.push(内容ハッシュの食い違い::候補にしか無い { 相対パス: 相対パス.clone() });
    }
    並び.sort_by(|左, 右| 左.相対パス().cmp(右.相対パス()));
    並び
}

impl 内容ハッシュの食い違い {
    fn 相対パス(&self) -> &PathBuf {
        match self {
            Self::基準にしか無い { 相対パス } | Self::候補にしか無い { 相対パス } | Self::中身が違う { 相対パス, .. } => 相対パス,
        }
    }
}

impl fmt::Display for 内容ハッシュの食い違い {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::基準にしか無い { 相対パス } => write!(書き手, "{}は基準の表にしか無い", 相対パス.display()),
            Self::候補にしか無い { 相対パス } => write!(書き手, "{}は候補の表にしか無い", 相対パス.display()),
            Self::中身が違う { 相対パス, 基準の値, 候補の値 } => write!(書き手, "{}の中身が違う(基準{基準の値:016x}、候補{候補の値:016x})", 相対パス.display()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn 表(項目: &[(&str, u64)]) -> BTreeMap<PathBuf, u64> {
        項目.iter().map(|(パス, 値)| (PathBuf::from(パス), *値)).collect()
    }

    #[test]
    fn 同じ表どうしは食い違いを持たない() {
        let 基準 = 表(&[("a", 1), ("b", 2)]);
        assert!(全部並べる(&基準, &基準.clone()).is_empty());
    }

    #[test]
    fn 片方にしか無いものと中身の違うものを相対パスの順に全部並べる() {
        let 基準 = 表(&[("a", 1), ("b", 2), ("d", 4)]);
        let 候補 = 表(&[("b", 3), ("c", 9), ("d", 4)]);
        let 並び = 全部並べる(&基準, &候補);
        assert_eq!(
            並び,
            vec![
                内容ハッシュの食い違い::基準にしか無い { 相対パス: PathBuf::from("a") },
                内容ハッシュの食い違い::中身が違う {
                    相対パス: PathBuf::from("b"),
                    基準の値: 2,
                    候補の値: 3
                },
                内容ハッシュの食い違い::候補にしか無い { 相対パス: PathBuf::from("c") },
            ]
        );
    }
}
