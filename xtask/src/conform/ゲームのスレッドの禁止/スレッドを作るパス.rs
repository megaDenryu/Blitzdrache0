// Rustの原文からスレッドを作るパスの使用箇所を探す工程。原文を受け、パスの先頭の行番号を返す。
// コメントと文字列を除き、空白と改行を挟むパスも読む。useの別名・波括弧でまとめた取り込み(`use std::thread::{spawn}` のあと `spawn` を呼ぶ形)・外部ライブラリを介したスレッド生成は解析しない。

use super::super::原文の字句解析::コードだけの行一覧;

pub(super) fn find使用箇所(内容: &str) -> Vec<usize> {
    let mut トークンlist = Vec::new();
    for (行の添字, 行) in コードだけの行一覧(内容).iter().enumerate() {
        let 行番号 = 行の添字 + 1;
        let mut 語 = String::new();
        for 文字 in 行.chars().chain(std::iter::once(' ')) {
            if 文字.is_alphanumeric() || 文字 == '_' {
                語.push(文字);
                continue;
            }
            if !語.is_empty() {
                トークンlist.push((std::mem::take(&mut 語), 行番号));
            }
            if !文字.is_whitespace() {
                トークンlist.push((文字.to_string(), 行番号));
            }
        }
    }
    トークンlist
        .windows(4)
        .filter(|連続した字句| 連続した字句[0].0 == "thread" && 連続した字句[1].0 == ":" && 連続した字句[2].0 == ":" && matches!(連続した字句[3].0.as_str(), "spawn" | "Builder"))
        .map(|連続した字句| 連続した字句[0].1)
        .collect()
}
