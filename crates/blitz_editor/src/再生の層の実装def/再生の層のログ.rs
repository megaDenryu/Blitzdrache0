use blitz_chunk_editing_export::書き出した世界;
use blitz_game_host::{声の出口, 声の指示の反映結果};
use blitz_person_editing_core::読んだ人物のフォルダー;
use blitz_running_world::音の波形を読めないError;
use blitz_world_execution::ホストが使う名前::ゲーム進行の要約;

pub(super) fn 置いた人物をログへ書く(フォルダー: &読んだ人物のフォルダー) {
    let 名前list: Vec<&str> = フォルダー.iter置く人物().map(|人物| 人物.定義().名前().文字列()).collect();
    if 名前list.is_empty() {
        log::info!("[blitz_editor] 置いた人物: 0件");
    } else {
        log::info!("[blitz_editor] 置いた人物: {}件({})", 名前list.len(), 名前list.join("、"));
    }
}

/// @coupled 同じ項目の件数を、`書き出しの結果の文::書き出しの結果の文を作る` がお知らせ欄へ出す。読み飛ばした人物定義の区切りはファイルごとに、ほかは1件ずつ書く。
pub(super) fn 書き出しの結果をログへ書く(書き出した: &書き出した世界) {
    for 読み飛ばし in 書き出した.読み飛ばした区切りlist() {
        log::warn!("[blitz_editor] 人物定義の知らない区切りを読み飛ばした: {}: {}", 読み飛ばし.ファイル(), 読み飛ばし.区切りの名前list().join("、"));
    }
    let 結果 = 書き出した.プレハブのベイク結果();
    for 知らせ in 結果.知らせlist() {
        log::warn!("[blitz_editor] プレハブのベイクの知らせ: {知らせ}");
    }
    for 断り in 結果.読めなかったか断られたプレハブlist() {
        log::warn!("[blitz_editor] プレハブのベイクの断り: {断り}");
    }
    let チャンクの結果 = 書き出した.チャンクの中身のベイク結果();
    for 知らせ in チャンクの結果.知らせlist() {
        log::warn!("[blitz_editor] チャンクの中身のベイクの知らせ: {知らせ}");
    }
    for 組めなかった in チャンクの結果.組めなかったチャンクの中身list() {
        log::warn!("[blitz_editor] {組めなかった}");
    }
}

pub(super) fn 人物の箱の個体数をログへ書く(個体数: usize) {
    log::info!("[blitz_editor] 人物の箱: {個体数}件");
}

/// @coupled 止めるときのゲームの進行の要約の報告行を、`blitz_app` の終了時の報告と同じ「見出し: 値」の形式で書く。
pub(super) fn ゲームの進行の報告行をログへ書く(要約: &ゲーム進行の要約) {
    for 行 in 要約.報告行一覧() {
        log::info!("[blitz_editor] ゲームの進行: {}: {}", 行.見出し(), 行.値());
    }
}

/// @contract 再生を始めるときに1回だけ呼ぶ。
pub(super) fn 声の出口を開けなかった理由をログへ書く(出口: &声の出口) {
    if let Some(理由) = 出口.開けなかった理由() {
        log::warn!("[blitz_editor] [声] 音の出口を開けなかったため、声を鳴らさない: {理由}");
    }
}

pub(super) fn 声の指示の反映結果をログへ書く(結果: Result<声の指示の反映結果, 音の波形を読めないError>) {
    match 結果 {
        Ok(声の指示の反映結果::変わらない) => {}
        Ok(声の指示の反映結果::止めた) => log::info!("[blitz_editor] [声] 止めた"),
        Ok(声の指示の反映結果::鳴らした(素材)) => log::info!("[blitz_editor] [声] 鳴らした: {}", 素材.toアセットid()),
        Ok(声の指示の反映結果::素材が無い(素材)) => log::info!("[blitz_editor] [声] 声が無い: {}", 素材.toアセットid()),
        Ok(声の指示の反映結果::出口が無いので鳴らさない(素材)) => log::info!("[blitz_editor] [声] 出口が無いので鳴らさない: {}", 素材.toアセットid()),
        Err(失敗) => log::error!("[blitz_editor] [声] 声を読めなかった: {失敗}"),
    }
}
