//! `scene-table`: 人物ごとに、すべての章と時間帯の組について、判定と合ったすべての場面の番号と、判定が選んだ場面の居場所と様子と、警告を出す。

use blitz_person_editing_core::{人物の識別子, 場面の警告, 読んだ人物のフォルダー};
use serde_json::Value;

use crate::コマンド名::コマンド名;
use crate::人物の選択::try_人物を選ぶ;
use crate::出力::{出力できる結果, 出力の接頭辞, 成功結果の欄map};
use crate::場面の表の出力::人物の表;
use crate::警告の出力::警告listをjsonにする;

/// 場面の表の結果とは、出力対象の人物ごとの表と、その人物たちのすべての警告の組のことである。
pub(super) struct 場面の表の結果<'フォルダー> {
    人物の表list: Vec<人物の表<'フォルダー>>,
}

impl<'フォルダー> 場面の表の結果<'フォルダー> {
    /// 指定の人物がフォルダーに無いときは、理由の文を返す。
    pub(super) fn try_new(フォルダー: &'フォルダー 読んだ人物のフォルダー, 指定: Option<&人物の識別子>) -> Result<Self, String> {
        let 人物の表list = try_人物を選ぶ(フォルダー, 指定)?.into_iter().map(人物の表::from人物).collect();
        Ok(Self { 人物の表list })
    }

    fn 警告list(&self) -> Vec<場面の警告<'フォルダー>> {
        self.人物の表list.iter().flat_map(|表| 表.警告list().iter().cloned()).collect()
    }
}

impl 出力できる結果 for 場面の表の結果<'_> {
    fn to出力のjson(&self) -> Value {
        let mut 欄map = 成功結果の欄map(コマンド名::場面の表);
        欄map.insert("人物".to_string(), Value::from(self.人物の表list.iter().map(人物の表::to出力のjson).collect::<Vec<_>>()));
        欄map.insert("警告".to_string(), 警告listをjsonにする(&self.警告list()));
        Value::Object(欄map)
    }

    fn to人が読む行list(&self) -> Vec<String> {
        let mut 行list = vec![format!("{出力の接頭辞} {} {}人", コマンド名::場面の表.文字列(), self.人物の表list.len())];
        行list.extend(self.人物の表list.iter().flat_map(人物の表::to行list));
        行list
    }
}
