//! @explain 宣言の種類に応じて入力欄を選び、保存されている値を表示する。

use blitz_editor_view::{ファイルを映すパネルの操作, 小さく淡い文字};
use blitz_game_catalog::コンポーネントの欄の値;
use blitz_prefab_editing_core::{公開パラメータの値, 公開パラメータの許す範囲};
use sengen_egui::{ノード, ボタン, 一行テキスト入力, 文字表示, 選択欄, 選択肢};

use super::super::公開パラメータの値の操作def::公開パラメータの値の操作;
use super::super::公開パラメータの範囲の端def::公開パラメータの範囲の端;
use super::インスタンスの公開パラメータの行;

impl インスタンスの公開パラメータの行 {
    pub(super) fn 値の欄を組む(&self) -> Vec<ノード<ファイルを映すパネルの操作>> {
        let 対象 = self.対象;
        let ファイル = self.ファイル;
        let 範囲 = self.内側の宣言.許す範囲();
        if let 公開パラメータの許す範囲::プレハブの参照(_) = 範囲 {
            return vec![
                文字表示(self.今の値の表示.clone()).into(),
                ボタン("プレハブを選ぶ…", 公開パラメータの値の操作::候補一覧を開く(対象).intoパネルの操作(ファイル)).into(),
            ];
        }
        let 欄の鍵 = format!("インスタンスの公開パラメータ {ファイル:?} {対象:?}");
        let 通知 = move |入力| 公開パラメータの値の操作::欄を確定する(対象, 入力).intoパネルの操作(ファイル);
        let 欄に出す値 = self.今の値.as_ref().and_then(|値| {
            if 値.種類() != 範囲.値の種類() {
                return None;
            }
            match 値 {
                公開パラメータの値::欄の値(値) => Some(to入力欄の文字(値)),
                公開パラメータの値::プレハブの参照(_) => None,
            }
        });
        let 単位 = match 範囲 {
            公開パラメータの許す範囲::長さ(..) => Some("メートル"),
            公開パラメータの許す範囲::角度(..) => Some("度"),
            公開パラメータの許す範囲::番号(..) | 公開パラメータの許す範囲::選択肢 | 公開パラメータの許す範囲::文 | 公開パラメータの許す範囲::プレハブの参照(_) => None,
        };
        let mut 部品list: Vec<ノード<ファイルを映すパネルの操作>> = 単位.into_iter().map(|単位| 文字表示(単位).装飾(小さく淡い文字).into()).collect();
        if 欄に出す値.is_none() {
            部品list.push(文字表示(self.今の値の表示.clone()).into());
        }
        let 欄に出す値 = 欄に出す値.unwrap_or_default();
        if let (公開パラメータの許す範囲::選択肢, Some(名前list)) = (範囲, &self.選べる名前list) {
            let 選択肢list = 名前list.iter().map(|名前| 選択肢(名前.as文字列().to_owned(), 通知(名前.as文字列().to_owned()))).collect();
            部品list.push(選択欄(欄の鍵, 欄に出す値, 選択肢list).into());
        } else {
            部品list.push(一行テキスト入力(欄に出す値, 通知).確定時のみ発行(欄の鍵).幅いっぱい().into());
        }
        部品list.extend(公開パラメータの範囲の端::全部.into_iter().filter_map(|端| {
            let (値, 単位) = 端.find欄の値と単位(範囲)?;
            (!値.is_empty()).then(|| ノード::from(文字表示(format!("{} {値}{単位}", 端.見出し())).装飾(小さく淡い文字)))
        }));
        部品list
    }
}

fn to入力欄の文字(値: &コンポーネントの欄の値) -> String {
    match 値 {
        コンポーネントの欄の値::長さ(長さ) => 長さ.メートル().to_string(),
        コンポーネントの欄の値::角度(角度) => 角度.ラジアン().to_degrees().to_string(),
        コンポーネントの欄の値::番号(番号) => 番号.番号().to_string(),
        コンポーネントの欄の値::選択肢(名前) => 名前.as文字列().to_owned(),
        コンポーネントの欄の値::文(文) => 文.clone(),
    }
}
