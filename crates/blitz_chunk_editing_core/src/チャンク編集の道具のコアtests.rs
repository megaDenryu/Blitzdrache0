//! チャンク編集の道具のコアの試験。設計正本の判断17の「枠を壊す反例の表」のうち層5の行と、保存1回の往復と、版1からの変換と、縁をまたぐ筆と、材質のコマンドを確かめる。

#[path = "チャンク編集の道具のコアtests/混在する筆の動きtests.rs"]
mod 混在する筆の動きtests;
#[path = "チャンク編集の道具のコアtests/編集中のチャンクにする段取り.rs"]
pub(crate) mod 編集中のチャンクにする段取り;
#[path = "チャンク編集の道具のコアtests/造成の押し当てtests.rs"]
mod 造成の押し当てtests;
#[path = "チャンク編集の道具のコアtests/造成の押し当てtest準備.rs"]
mod 造成の押し当てtest準備;

#[path = "チャンク編集の道具のコアtests/世界のファイルを開く段取り.rs"]
mod 世界のファイルを開く段取り;
#[path = "チャンク編集の道具のコアtests/保存tests.rs"]
mod 保存tests;
#[path = "チャンク編集の道具のコアtests/保存の区画tests.rs"]
mod 保存の区画tests;
#[path = "チャンク編集の道具のコアtests/材質のコマンドtests.rs"]
mod 材質のコマンドtests;
#[path = "チャンク編集の道具のコアtests/水平の位置の高さtests.rs"]
mod 水平の位置の高さtests;
#[path = "チャンク編集の道具のコアtests/版一の変換tests.rs"]
mod 版一の変換tests;
#[path = "チャンク編集の道具のコアtests/確かめとやり直しtests.rs"]
mod 確かめとやり直しtests;
#[path = "チャンク編集の道具のコアtests/筆のドラッグを確定できない理由tests.rs"]
mod 筆のドラッグを確定できない理由tests;
#[path = "チャンク編集の道具のコアtests/筆の動きtests.rs"]
mod 筆の動きtests;
#[path = "チャンク編集の道具のコアtests/筆の計算tests.rs"]
mod 筆の計算tests;
#[path = "チャンク編集の道具のコアtests/縁をまたぐ材質の筆tests.rs"]
mod 縁をまたぐ材質の筆tests;
#[path = "チャンク編集の道具のコアtests/縁をまたぐ筆tests.rs"]
mod 縁をまたぐ筆tests;
