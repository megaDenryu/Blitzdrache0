//! 「見出し: 0=9 1=6」の形で1行に並ぶ、添字順の数の一覧の読み取り。触れるのは原文と、破れを包む親のメソッドだけである。
//!
//! 添字が0から1つずつ増えることを課すのは、飛んだ添字を詰めて読むと別の添字の値を返すためである。
//! 距離区分別やセット別の数はこの形で並び、添字がそのまま区分の番号を指す。
//!
//! 項が1つも無い実行はアプリが「なし」と綴るため、その文字列をここが知り、空の一覧として返す。

use super::報告の行;
use crate::acceptance::error::{報告の読み取りError, 検収Error};
use crate::report_heading::報告の見出し;

/// 項が1つも無いことをアプリが綴る語。
const 項が無いことの文字列: &str = "なし";

impl 報告の行 {
    pub fn try_見出しに続く添字順の数一覧<数: std::str::FromStr>(&self, 見出し: &報告の見出し) -> Result<Vec<数>, 検収Error> {
        let 本文 = 見出し.見出しに続く本文(self.原文());
        if 本文 == 項が無いことの文字列 {
            return Ok(Vec::new());
        }
        let mut 一覧 = Vec::new();
        for 項 in 本文.split_whitespace() {
            let (添字, 値) = self.try_項を添字と値へ切る(見出し, 項)?;
            if 一覧.len() != 添字 {
                return Err(self.破れを包む(報告の読み取りError::見出しに続く添字が0から昇順に並んでいない {
                    見出し: 見出し.clone(),
                    本文: 本文.to_string(),
                }));
            }
            一覧.push(値);
        }
        Ok(一覧)
    }

    fn try_項を添字と値へ切る<数: std::str::FromStr>(&self, 見出し: &報告の見出し, 項: &str) -> Result<(usize, 数), 検収Error> {
        let 対でない = || {
            self.破れを包む(報告の読み取りError::見出しに続く項が添字と値の対でない {
                見出し: 見出し.clone(), 項: 項.to_string()
            })
        };
        let (添字, 値) = 項.split_once('=').ok_or_else(対でない)?;
        Ok((添字.parse().map_err(|_| 対でない())?, 値.parse().map_err(|_| 対でない())?))
    }
}
