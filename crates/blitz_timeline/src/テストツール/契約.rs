//! @explain blitz_timeline の契約の回帰テスト。

#[path = "契約/呼ばれた順の記録test準備.rs"]
mod 呼ばれた順の記録test準備;

#[path = "契約/同じ時刻の順.rs"]
mod 同じ時刻の順;
#[path = "契約/始める.rs"]
mod 始める;
#[path = "契約/構築の確かめ.rs"]
mod 構築の確かめ;
#[path = "契約/止める.rs"]
mod 止める;
#[path = "契約/決定性.rs"]
mod 決定性;
#[path = "契約/登録簿に無い種類.rs"]
mod 登録簿に無い種類;
#[path = "契約/進む.rs"]
mod 進む;
#[path = "契約/飛び移る.rs"]
mod 飛び移る;
