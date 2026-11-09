use blitz_editor_core::絶対ディレクトリパス;
use blitz_design::M不変Data;
use blitz_editor_view::ブリッツランチャーの画面def::{ランチャーの表示文, ランチャーの表示行, ランチャーの行の状態, ランチャーの行の番号};
use crate::ブリッツランチャーのプロジェクトの一覧def::ブリッツランチャーのプロジェクトの一覧;
use crate::プロジェクトの目印def::プロジェクトの目印;
use super::ランチャーの操作errordef::ランチャーの操作Error;

#[derive(Clone)]
pub(super) struct ランチャーの登録行List {
    フォルダーlist: Vec<絶対ディレクトリパス>,
    表示行list: Vec<ランチャーの表示行>,
}
impl M不変Data for ランチャーの登録行List {}
impl ランチャーの登録行List {
    pub(super) fn read(一覧: &ブリッツランチャーのプロジェクトの一覧) -> Self {
        let mut フォルダーlist = Vec::new();
        let mut 表示行list = Vec::new();
        for (番号, 行) in 一覧.新しい順の行().into_iter().enumerate() {
            let フォルダー = 行.フォルダー();
            let (名前と理由, 状態) = read行の名前と状態(フォルダー);
            let 日時 = 行.最後に開いた時刻().to協定世界時の時刻();
            let 表示 = format!("{名前と理由}    {フォルダー}    {} 協定世界時", 日時.文字列());
            フォルダーlist.push(フォルダー.clone());
            表示行list.push(ランチャーの表示行::from表示(ランチャーの行の番号::from表示順(番号), ランチャーの表示文::from文字列(表示), 状態));
        }
        Self { フォルダーlist, 表示行list }
    }
    pub(super) fn 表示行list(&self) -> &[ランチャーの表示行] { &self.表示行list }
    pub(super) fn try_宛先(&self, 番号: ランチャーの行の番号) -> Result<&絶対ディレクトリパス, ランチャーの操作Error> {
        self.フォルダーlist.get(番号.添字()).ok_or(ランチャーの操作Error::行が無い)
    }
    pub(super) fn try_開ける宛先(&self, 番号: ランチャーの行の番号) -> Result<&絶対ディレクトリパス, ランチャーの操作Error> {
        let 行 = self.表示行list.get(番号.添字()).ok_or(ランチャーの操作Error::行が無い)?;
        match 行.状態() {
            ランチャーの行の状態::開ける => self.try_宛先(番号),
            ランチャーの行の状態::開けない => Err(ランチャーの操作Error::開けない行),
        }
    }
}
fn read行の名前と状態(フォルダー: &絶対ディレクトリパス) -> (String, ランチャーの行の状態) {
    match std::fs::metadata(フォルダー.外部の道具へ渡すパス()) {
        Ok(属性) if 属性.is_dir() => match プロジェクトの目印::try_read(フォルダー) {
            Ok(目印) => (目印.名前().文字列().to_owned(), ランチャーの行の状態::開ける),
            Err(理由) => (format!("{}: {理由}", フォルダー.名前の表記()), ランチャーの行の状態::開けない),
        },
        Ok(_) => (format!("{}: 見つかりません", フォルダー.名前の表記()), ランチャーの行の状態::開けない),
        Err(理由) if 理由.kind() == std::io::ErrorKind::NotFound => (format!("{}: 見つかりません", フォルダー.名前の表記()), ランチャーの行の状態::開けない),
        Err(理由) => (format!("{}: {理由}", フォルダー.名前の表記()), ランチャーの行の状態::開けない),
    }
}
