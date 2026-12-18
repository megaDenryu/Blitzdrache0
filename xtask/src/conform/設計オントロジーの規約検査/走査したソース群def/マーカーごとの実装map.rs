//! @explain @contract 全ソースから設計解釈マーカーの実装を1度だけ集め、マーカーごとに順序を保って保持し、検索できるようにする。
//! 各行の見出しは1度だけ読み、正規形のトレイト名を表で照合する。各実装列は入力のファイル順・行の昇順を保つ。

use std::collections::HashMap;

use super::super::実装の見出しdef::implの見出しを読む;
use super::super::行の照合::名前で読める表記;
use super::super::設計解釈マーカーの一覧::設計解釈マーカー;
use super::super::設計解釈マーカーの実装def::設計解釈マーカーの実装;
use super::super::走査したソースdef::走査したソース;

pub(super) struct マーカーごとの実装Map {
    実装map: HashMap<設計解釈マーカー, Vec<設計解釈マーカーの実装>>,
}

impl マーカーごとの実装Map {
    pub(super) fn fromソースlist(ソースlist: &[走査したソース]) -> Self {
        let 名前map: HashMap<String, 設計解釈マーカー> = 設計解釈マーカー::全部の一覧()
            .into_iter()
            .flat_map(|マーカー| [(マーカー.名前().to_string(), マーカー), (format!("blitz_design::{}", マーカー.名前()), マーカー)])
            .collect();
        let mut 実装map: HashMap<設計解釈マーカー, Vec<設計解釈マーカーの実装>> = HashMap::new();
        for ソース in ソースlist {
            let 行list = ソース.行list();
            for 添字 in 0..行list.len() {
                let Some(構文) = implの見出しを読む(行list, 添字).map(|見出し| 見出し.構文を取り出す()) else {
                    continue;
                };
                let Some(&マーカー) = 構文.トレイトの表記().and_then(|名前| 名前map.get(名前)) else {
                    continue;
                };
                if let Some(型名) = 名前で読める表記(構文.対象.名前()) {
                    実装map.entry(マーカー).or_default().push(設計解釈マーカーの実装 {
                        マーカー,
                        型名,
                        対象の型の表記: 構文.対象.表記().to_string(),
                        パス: ソース.パス().to_path_buf(),
                        行番号: 添字 + 1,
                    });
                }
            }
        }
        Self { 実装map }
    }

    pub(super) fn 実装list(&self, マーカー: 設計解釈マーカー) -> &[設計解釈マーカーの実装] {
        self.実装map.get(&マーカー).map_or(&[], Vec::as_slice)
    }
}
