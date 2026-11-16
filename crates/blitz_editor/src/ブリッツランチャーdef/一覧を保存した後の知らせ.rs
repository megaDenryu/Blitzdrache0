// 一覧を変えて保存した結果から、知らせの行の文を作る工程。
use super::ランチャーの操作errordef::ランチャーの操作Error;
use crate::ブリッツランチャーのプロジェクトの一覧def::一覧のwriteError;
use blitz_editor_core::書き戻した結果;
use blitz_editor_view::ブリッツランチャーの画面def::ランチャーの表示文;

pub(super) fn to知らせの文(保存の結果: Result<書き戻した結果, 一覧のwriteError>) -> ランチャーの表示文 {
    let 文 = match 保存の結果 {
        Err(理由) => ランチャーの操作Error::from(理由).to_string(),
        Ok(書き戻した結果::新しいバージョンで断ったため書かなかった) => "一覧のバージョンが新しいため、この起動では一覧へ書き戻しません".to_owned(),
        Ok(書き戻した結果::入出力に失敗したため書かなかった) => "一覧を読めなかったため、この起動では一覧へ書き戻しません".to_owned(),
        Ok(書き戻した結果::書いた) => "プロジェクトの一覧を保存しました".to_owned(),
    };
    ランチャーの表示文::from文字列(文)
}
