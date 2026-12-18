//! @explain @contract @coupled 「見出し: 0=9 1=6」の形で1行に並ぶ、添字順の数の一覧の読み取り。触れるのは原文と、検収エラーにする親型のメソッドだけである。
//!
//! 添字が0から1ずつ増えることを求めるのは、飛んだ添字を詰めて読むと別の添字の値を返すためである。
//! 距離区分別やセット別の数はこの形で並び、添字がそのまま区分の番号を指す。
//!
//! 項が1つも無い実行ではアプリが「なし」と出力するため、その文字列をここで判定して空の一覧として返す。

use super::報告の行;
use crate::acceptance::error::{報告の読み取りError, 検収Error};
use crate::報告の見出しdef::報告の見出し;

/// @coupled 項が1つも無いときにアプリが出力する文字列。
const 項なしを表す文字列: &str = "なし";

impl 報告の行 {
    pub fn try_parse見出しに続く添字順の数list<数: std::str::FromStr>(&self, 見出し: &報告の見出し) -> Result<Vec<数>, 検収Error> {
        let 本文 = 見出し.見出しに続く本文(self.原文());
        if 本文 == 項なしを表す文字列 {
            return Ok(Vec::new());
        }
        let mut 一覧 = Vec::new();
        for 項 in 本文.split_whitespace() {
            let (添字, 値) = self.try_parse項(見出し, 項)?;
            if 一覧.len() != 添字 {
                return Err(self.検収エラーにする(報告の読み取りError::見出しに続く添字が0から昇順に並んでいない {
                    見出し: 見出し.clone(),
                    本文: 本文.to_string(),
                }));
            }
            一覧.push(値);
        }
        Ok(一覧)
    }

    fn try_parse項<数: std::str::FromStr>(&self, 見出し: &報告の見出し, 項: &str) -> Result<(usize, 数), 検収Error> {
        let 形式違いのエラー = || {
            self.検収エラーにする(報告の読み取りError::見出しに続く項が添字と値の対でない {
                見出し: 見出し.clone(), 項: 項.to_string()
            })
        };
        let (添字, 値) = 項.split_once('=').ok_or_else(形式違いのエラー)?;
        Ok((添字.parse().map_err(|_| 形式違いのエラー())?, 値.parse().map_err(|_| 形式違いのエラー())?))
    }
}
