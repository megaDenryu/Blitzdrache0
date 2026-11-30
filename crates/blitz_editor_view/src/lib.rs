//! エディター基盤の画面(ネイティブ版エディターの層4)のクレート。SengenEguiで組む上の2つの領域(ツールバー・お知らせ欄)と、その下でパネル(シーンビュー・見下ろし図・インスペクター・棚)を置き直せる並べ方の容器と、パネルの並べ方の規則(`エディターのパネルの並べ方`)と、シーンビューごとの欄が知らせた前回の状態から答える入力の振り分けとシーンビューの配置と、シーンビューの映し方と描き方を選ぶ操作とそのボタンの表示の値を持つ。
//! あわせて、ファイルの開閉(新しく作る・開く・保存する・閉じる、および未保存のファイルの確認)と、エディターの全部の操作の識別子・表示の文言・ショートカットキー・押せる条件を1か所で宣言したエディターの操作の一覧と、組み込みの行と名乗りから作る行を合わせた全部の操作の宣言(`エディターの操作の宣言List`)と、それに照らしたキーの照合(修飾キーの完全な一致と、文字か数を打っている最中かの判定)と、取り消し・やり直しのボタンと、操作の失敗と完了を知らせるお知らせ欄と、未保存の印を付けたウィンドウの題名と、道具の画面が区画へ部品を差し込むトレイト(`道具のパネル`)と、道具の画面が同じ見た目で組む部品(棚のカード・編集モードのボタン列とボタン・棚の中で道具を選ぶボタン)と、ツールバーの先頭へ出す編集対象の見出しと、登録した編集の道具の識別子と名乗り(`道具の識別子`・`道具の名乗り`・`道具の名乗りList`)と、登録した `ファイルを映すパネル` の識別子と名乗りと貸し手(`ファイルを映すパネルの識別子`・`ファイルを映すパネルの名乗り`・`ファイルを映すパネルの名乗りList`・`ファイルを映すパネルの貸し手`)と、層3のインスペクターの欄の記述を部品に描いて確定した変更を返す確定前の欄の変更(`確定前の欄の変更`・`欄の操作`)を持つ。
//! あわせて、どの編集の道具も使うギズモの共有の部分(モジュール `ギズモ`。取っ手・図形・つかみ・操作量)と、その計算が使う倍精度の位置・変位・向きと視線の光線と、シーンビューの中の画素の位置と世界の点の投影結果と、投影が世界の点を映すトレイト(`世界の点を映せる投影`)を持つ。
//!
//! 注意: このクレートが依存してよいのは blitz_display・sengen_egui・egui・層3の blitz_editor_core・数学の型の blitz_math・OS 標準の画面の rfd と、設計解釈マーカーの正本 blitz_design だけであり、`xtask/src/conform/依存の白リスト/ledger.rs` の白リストが機械で強制する。
//! rfd を呼ぶのは `ファイルの選び方` だけである(判断19)。
//! エンジン(blitz_render・blitz_engine)・見え方・地形・winit を知らないため、カメラの操作・3Dの描画・ウィンドウの出来事の受け取りは層6(エディターの実行ファイル)が持つ。
//! blitz_design を足すのは、値の型へ設計解釈マーカーを付けるためであり、blitz_design はどのクレートにも依存しない。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「層と依存の向き」と段階Dの手順(9)の契約の7。
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "ブリッツランチャーの画面def.rs"]
pub mod ブリッツランチャーの画面def;

#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;

#[path = "web画面def.rs"]
mod web画面def;
#[path = "お知らせdef.rs"]
mod お知らせdef;
#[path = "お知らせ欄def.rs"]
mod お知らせ欄def;
#[path = "ウィンドウの題名def.rs"]
mod ウィンドウの題名def;
#[path = "エディターのパネルの並べ方def.rs"]
mod エディターのパネルの並べ方def;
#[path = "エディターの操作の一覧.rs"]
mod エディターの操作の一覧;
#[path = "エディターの操作の宣言def.rs"]
mod エディターの操作の宣言def;
#[path = "エディターの操作の宣言listdef.rs"]
mod エディターの操作の宣言listdef;
#[path = "エディターの画面def.rs"]
mod エディターの画面def;
#[path = "ギズモ.rs"]
mod ギズモ;
#[path = "ギズモの操作kinddef.rs"]
mod ギズモの操作kinddef;
#[path = "クリックとみなす距離def.rs"]
mod クリックとみなす距離def;
#[path = "ゲームビューの欄の描画先def.rs"]
mod ゲームビューの欄の描画先def;
#[path = "ゲームビューの欄へ重ねるものdef.rs"]
mod ゲームビューの欄へ重ねるものdef;
#[path = "ゲームビュー欄の前回の状態def.rs"]
mod ゲームビュー欄の前回の状態def;
#[path = "ショートカットキーdef.rs"]
mod ショートカットキーdef;
#[path = "シーンビューが受け取りうる入力def.rs"]
mod シーンビューが受け取りうる入力def;
#[path = "シーンビューごとの描画の知らせmapdef.rs"]
mod シーンビューごとの描画の知らせmapdef;
#[path = "シーンビューの中の画素の位置def.rs"]
mod シーンビューの中の画素の位置def;
#[path = "シーンビューの描き方def.rs"]
mod シーンビューの描き方def;
#[path = "シーンビューの映し方def.rs"]
mod シーンビューの映し方def;
#[path = "シーンビューへ重ねる線def.rs"]
mod シーンビューへ重ねる線def;
#[path = "シーンビューへ重ねる線を描く.rs"]
mod シーンビューへ重ねる線を描く;
#[path = "シーンビュー欄の前回の状態def.rs"]
mod シーンビュー欄の前回の状態def;
#[path = "ツールバーの構成def.rs"]
mod ツールバーの構成def;
#[path = "テクスチャのブラシの半径def.rs"]
mod テクスチャのブラシの半径def;
#[path = "テクスチャのブラシの設定def.rs"]
mod テクスチャのブラシの設定def;
#[path = "テクスチャのブラシの設定の変更def.rs"]
mod テクスチャのブラシの設定の変更def;
#[path = "パネルが借りる外の値def.rs"]
mod パネルが借りる外の値def;
#[path = "パネルの操作def.rs"]
mod パネルの操作def;
#[path = "パネルの番号def.rs"]
mod パネルの番号def;
#[path = "ファイルの操作def.rs"]
mod ファイルの操作def;
#[path = "ファイルの選び方def.rs"]
mod ファイルの選び方def;
#[path = "ファイルの開閉def.rs"]
mod ファイルの開閉def;
#[path = "ファイルを映すパネルdef.rs"]
mod ファイルを映すパネルdef;
#[path = "ファイルを映すパネルが求める操作def.rs"]
mod ファイルを映すパネルが求める操作def;
#[path = "ファイルを映すパネルの値def.rs"]
mod ファイルを映すパネルの値def;
#[path = "ファイルを映すパネルの名乗りdef.rs"]
mod ファイルを映すパネルの名乗りdef;
#[path = "ファイルを映すパネルの名乗りlistdef.rs"]
mod ファイルを映すパネルの名乗りlistdef;
#[path = "ファイルを映すパネルの変更def.rs"]
mod ファイルを映すパネルの変更def;
#[path = "ファイルを映すパネルの操作def.rs"]
mod ファイルを映すパネルの操作def;
#[path = "ファイルを映すパネルの新しい値と求める操作def.rs"]
mod ファイルを映すパネルの新しい値と求める操作def;
#[path = "ファイルを映すパネルの識別子def.rs"]
mod ファイルを映すパネルの識別子def;
#[path = "ファイルを映すパネルの貸し手def.rs"]
mod ファイルを映すパネルの貸し手def;
#[path = "ブラシの半径の範囲def.rs"]
mod ブラシの半径の範囲def;
#[path = "ブラシの強さdef.rs"]
mod ブラシの強さdef;
#[path = "ブラシの範囲の輪def.rs"]
mod ブラシの範囲の輪def;
#[path = "ブラシの線形の色def.rs"]
mod ブラシの線形の色def;
#[path = "ブラシの設定def.rs"]
mod ブラシの設定def;
#[path = "ブラシの設定の変更def.rs"]
mod ブラシの設定の変更def;
#[path = "ブラシの輪の三角形def.rs"]
mod ブラシの輪の三角形def;
#[path = "ブラシの輪の部分def.rs"]
mod ブラシの輪の部分def;
#[path = "ブラシの輪を置く平面def.rs"]
mod ブラシの輪を置く平面def;
#[path = "ブラシの輪を置く面def.rs"]
mod ブラシの輪を置く面def;
#[path = "ミュシャ風の装飾def.rs"]
mod ミュシャ風の装飾def;
#[path = "世界の点の投影結果def.rs"]
mod 世界の点の投影結果def;
#[path = "世界の点を映せる投影def.rs"]
mod 世界の点を映せる投影def;
#[path = "並べ方の見本def.rs"]
mod 並べ方の見本def;
#[path = "主ボタンの形の寸法の変更def.rs"]
mod 主ボタンの形の寸法の変更def;
#[path = "保存キーdef.rs"]
mod 保存キーdef;
#[path = "倍精度の幾何def.rs"]
mod 倍精度の幾何def;
#[path = "再生の操作def.rs"]
mod 再生の操作def;
#[path = "再生の操作の表示def.rs"]
mod 再生の操作の表示def;
#[path = "再生の有無def.rs"]
mod 再生の有無def;
#[path = "取り込む画像ファイルの読み込みresultdef.rs"]
mod 取り込む画像ファイルの読み込みresultdef;
#[path = "名乗りの行の文言と保存キーdef.rs"]
mod 名乗りの行の文言と保存キーdef;
#[path = "図の上の距離def.rs"]
mod 図の上の距離def;
#[path = "図の上の距離の生成errordef.rs"]
mod 図の上の距離の生成errordef;
#[path = "図の視点def.rs"]
mod 図の視点def;
#[path = "宛先のファイルの情報def.rs"]
mod 宛先のファイルの情報def;
#[path = "履歴の操作def.rs"]
mod 履歴の操作def;
#[path = "押された順の画面から求めた操作listdef.rs"]
mod 押された順の画面から求めた操作listdef;
#[path = "押すと決まる宛先def.rs"]
mod 押すと決まる宛先def;
#[path = "押せる条件def.rs"]
mod 押せる条件def;
#[path = "操作の一覧の絞り込み文字列def.rs"]
mod 操作の一覧の絞り込み文字列def;
#[path = "操作の入口def.rs"]
mod 操作の入口def;
#[path = "操作の区分def.rs"]
mod 操作の区分def;
#[path = "操作の対象def.rs"]
mod 操作の対象def;
#[path = "操作の表示に使う値def.rs"]
mod 操作の表示に使う値def;
#[path = "操作の表示の文言def.rs"]
mod 操作の表示の文言def;
#[path = "文字の入力の状態def.rs"]
mod 文字の入力の状態def;
#[path = "映し方と描き方のボタンdef.rs"]
mod 映し方と描き方のボタンdef;
#[path = "映し方と描き方のボタンの表示def.rs"]
mod 映し方と描き方のボタンの表示def;
#[path = "映し方と描き方を選ぶ操作def.rs"]
mod 映し方と描き方を選ぶ操作def;
#[path = "欄の操作def.rs"]
mod 欄の操作def;
#[path = "次の履歴の項目def.rs"]
mod 次の履歴の項目def;
#[path = "画像を塗る位置def.rs"]
mod 画像を塗る位置def;
#[path = "画像を塗る位置の置き換えerrordef.rs"]
mod 画像を塗る位置の置き換えerrordef;
#[path = "画像を塗る操作def.rs"]
mod 画像を塗る操作def;
#[path = "画面から求めた操作def.rs"]
mod 画面から求めた操作def;
#[path = "画面のデザインdef.rs"]
mod 画面のデザインdef;
#[path = "画面の装飾.rs"]
mod 画面の装飾;
#[path = "画面の見た目の設定def.rs"]
mod 画面の見た目の設定def;
#[path = "確定前の欄の変更def.rs"]
mod 確定前の欄の変更def;
#[path = "絵を描く欄の前回の状態def.rs"]
mod 絵を描く欄の前回の状態def;
#[path = "編集の受け付けdef.rs"]
mod 編集の受け付けdef;
#[path = "編集モードの番号def.rs"]
mod 編集モードの番号def;
#[path = "編集対象の見出しdef.rs"]
mod 編集対象の見出しdef;
#[path = "視点の操作def.rs"]
mod 視点の操作def;
#[path = "視線の光線def.rs"]
mod 視線の光線def;
#[path = "読み込んだ画像ファイルdef.rs"]
mod 読み込んだ画像ファイルdef;
#[path = "識別子を添えたファイルを映すパネルの変更def.rs"]
mod 識別子を添えたファイルを映すパネルの変更def;
#[path = "輪の平面の上の変位def.rs"]
mod 輪の平面の上の変位def;
#[path = "道具のパネルdef.rs"]
mod 道具のパネルdef;
#[path = "道具のパネルの新しい値と求める操作def.rs"]
mod 道具のパネルの新しい値と求める操作def;
#[path = "道具の名乗りdef.rs"]
mod 道具の名乗りdef;
#[path = "道具の名乗りlistdef.rs"]
mod 道具の名乗りlistdef;
#[path = "道具の画面が組む部品.rs"]
mod 道具の画面が組む部品;
#[path = "道具の設定def.rs"]
mod 道具の設定def;
#[path = "道具の設定の変更def.rs"]
mod 道具の設定の変更def;
#[path = "道具の識別子def.rs"]
mod 道具の識別子def;
#[path = "道具へ渡す操作def.rs"]
mod 道具へ渡す操作def;
#[path = "選んでいるものの操作def.rs"]
mod 選んでいるものの操作def;
pub use エディターの操作の一覧::道具のボタンの宣言;
#[path = "欄の上に重ねたものdef.rs"]
mod 欄の上に重ねたものdef;
#[path = "道具の操作の表示def.rs"]
mod 道具の操作の表示def;
pub use 道具の操作の表示def::道具の操作の表示;

pub use blitz_art_nouveau_ornament::飾りの形::輪郭の形::{主ボタンの形の寸法, 主ボタンの形の寸法の項目, 刻み付きの範囲};
pub use web画面def::{Web画面, Web画面の変更, Web画面の表示, Web配信の待ち受け範囲, Web配信の操作, Web配信の状態, Web配信の設定, Web配信中の情報};
pub use お知らせdef::{お知らせ, お知らせKind};
pub use お知らせ欄def::{お知らせ欄, お知らせ欄の持ち主};
pub use ウィンドウの題名def::ウィンドウの題名;
pub use エディターのパネルの並べ方def::{エディターのパネルの並べ方, 見本が決めた見え方, 見本が置いたシーンビュー};
pub use エディターの操作の一覧::エディターの操作の一覧;
pub use エディターの操作の宣言def::エディターの操作の宣言;
pub use エディターの操作の宣言listdef::エディターの操作の宣言List;
pub use エディターの画面def::{エディターの画面, ファイルを映すパネルの知らせ, 借りた資源で描く画面, 再生中のインスペクター, 画面の操作};
pub use ギズモ::{ギズモの原点と取っ手の長さ, ギズモの取っ手, ギズモの図形, ギズモの操作量, ギズモの操作開始状態, ギズモの線, 画素の折れ線};
pub use ギズモの操作kinddef::ギズモの操作Kind;
pub use クリックとみなす距離def::クリックとみなす距離;
pub use ゲームビューの欄の描画先def::ゲームビューの欄の描画先;
pub use ゲームビューの欄へ重ねるものdef::ゲームビューの欄へ重ねるもの;
pub use ゲームビュー欄の前回の状態def::{ゲームビューを描く欄, ゲームビュー欄の前回の状態};
pub use ショートカットキーdef::{キーの読み方, ショートカットの組, ショートカットキー};
pub use シーンビューが受け取りうる入力def::シーンビューが受け取りうる入力;
pub use シーンビューの中の画素の位置def::シーンビューの中の画素の位置;
pub use シーンビューの描き方def::シーンビューの描き方Kind;
pub use シーンビューの映し方def::シーンビューの映し方Kind;
pub use シーンビューへ重ねる線def::{シーンビューへ重ねる線, 重ねる折れ線, 重ねる点, 重ねる色};
pub use シーンビュー欄の前回の状態def::{シーンビューを描く欄, シーンビュー欄の前回の状態};
pub use ツールバーの構成def::{ツールバーの構成, ツールバーの構成の変更};
pub use テクスチャのブラシの半径def::テクスチャのブラシの半径;
pub use テクスチャのブラシの設定def::テクスチャのブラシの設定;
pub use テクスチャのブラシの設定の変更def::テクスチャのブラシの設定の変更;
pub use パネルが借りる外の値def::パネルが借りる外の値;
pub use パネルの操作def::パネルの操作;
pub use パネルの番号def::{シーンビューの番号, パネルの番号, パネルの種類};
pub use ファイルの操作def::{ファイルの操作, 対象ファイルKind};
pub use ファイルの選び方def::{ダイアログへの決め打ちの答え, ファイルの選び方, 未保存のファイルの名前List, 未保存の確認の文言, 未保存の確認の答え, 異常終了からの復旧の答え};
pub use ファイルの開閉def::{ファイルの操作Error, ファイルの操作Result, ファイルの開閉};
pub use ファイルを映すパネルdef::ファイルを映すパネル;
pub use ファイルを映すパネルが求める操作def::ファイルを映すパネルが求める操作;
pub use ファイルを映すパネルの値def::ファイルを映すパネルの値;
pub use ファイルを映すパネルの名乗りdef::ファイルを映すパネルの名乗り;
pub use ファイルを映すパネルの名乗りlistdef::{ファイルを映すパネルの名乗りList, ファイルを映すパネルの名乗りListの生成Error};
pub use ファイルを映すパネルの変更def::ファイルを映すパネルの変更;
pub use ファイルを映すパネルの操作def::ファイルを映すパネルの操作;
pub use ファイルを映すパネルの新しい値と求める操作def::ファイルを映すパネルの新しい値と求める操作;
pub use ファイルを映すパネルの識別子def::{ファイルを映すパネルの識別子, ファイルを映すパネルの識別子の生成Error};
pub use ファイルを映すパネルの貸し手def::ファイルを映すパネルの貸し手;
pub use ブラシの半径の範囲def::ブラシの半径の範囲;
pub use ブラシの強さdef::ブラシの強さ;
pub use ブラシの範囲の輪def::ブラシの範囲の輪;
pub use ブラシの線形の色def::ブラシの線形の色;
pub use ブラシの設定def::ブラシの設定;
pub use ブラシの設定の変更def::ブラシの設定の変更;
pub use ブラシの輪の三角形def::ブラシの輪の三角形;
pub use ブラシの輪の部分def::ブラシの輪の部分;
pub use ブラシの輪を置く平面def::ブラシの輪を置く平面;
pub use ブラシの輪を置く面def::ブラシの輪を置く面;
pub use 世界の点の投影結果def::{世界の点の投影結果, 世界の点の投影結果の生成Error};
pub use 世界の点を映せる投影def::世界の点を映せる投影;
pub use 並べ方の見本def::並べ方の見本;
pub use 主ボタンの形の寸法の変更def::主ボタンの形の寸法の変更;
pub use 保存キーdef::保存キー;
pub use 倍精度の幾何def::{倍精度の位置, 倍精度の向き, 倍精度の変位};
pub use 再生の操作def::{再生の操作, 再生の選択肢の位置};
pub use 再生の操作の表示def::{再生の局面, 再生の操作の表示, 再生の選択肢の名前, 再生の選択肢の説明, 再生の選択肢の項目, 押せない理由の文};
pub use 再生の有無def::再生の有無;
pub use 取り込む画像ファイルの読み込みresultdef::取り込む画像ファイルの読み込みResult;
pub use 名乗りの行の文言と保存キーdef::名乗りの行の文言と保存キー;
pub use 図の上の距離def::図の上の距離;
pub use 図の上の距離の生成errordef::図の上の距離の生成Error;
pub use 図の視点def::図の視点;
pub use 宛先のファイルの情報def::{宛先のファイルの名前, 宛先のファイルの情報};
pub use 履歴の操作def::履歴の操作;
pub use 押すと決まる宛先def::押すと決まる宛先;
pub use 押せる条件def::{押せない理由, 押せる条件};
pub use 操作の一覧の絞り込み文字列def::操作の一覧の絞り込み文字列;
pub use 操作の入口def::操作の入口;
pub use 操作の区分def::操作の区分;
pub use 操作の対象def::操作の対象;
pub use 操作の表示に使う値def::{操作の表示に使う値, 操作の表示に使う再生の値, 選んでいるものの状況};
pub use 操作の表示の文言def::操作の表示の文言;
pub use 文字の入力の状態def::文字の入力の状態;
pub use 映し方と描き方のボタンの表示def::映し方と描き方のボタンの表示;
pub use 映し方と描き方を選ぶ操作def::映し方と描き方を選ぶ操作;
pub use 欄の上に重ねたものdef::欄の上に重ねたもの;
pub use 欄の操作def::欄の操作;
pub use 次の履歴の項目def::{履歴の操作の名前, 次の履歴の項目};
pub use 画像を塗る位置def::画像を塗る位置;
pub use 画像を塗る位置の置き換えerrordef::画像を塗る位置の置き換えError;
pub use 画像を塗る操作def::画像を塗る操作;
pub use 画面から求めた操作def::画面から求めた操作;
pub use 画面のデザインdef::画面のデザイン;
pub use 画面の装飾::標準のテーマ;
pub use 画面の見た目の設定def::画面の見た目の設定;
pub use 確定前の欄の変更def::確定前の欄の変更;
pub use 絵を描く欄の前回の状態def::絵を描く欄の前回の状態;
pub use 編集の受け付けdef::編集の受け付け;
pub use 編集モードの番号def::編集モードの番号;
pub use 編集対象の見出しdef::編集対象の見出し;
pub use 視点の操作def::{視点の向き, 視点の操作};
pub use 視線の光線def::視線の光線;
pub use 読み込んだ画像ファイルdef::読み込んだ画像ファイル;
pub use 識別子を添えたファイルを映すパネルの変更def::識別子を添えたファイルを映すパネルの変更;
pub use 輪の平面の上の変位def::輪の平面の上の変位;
pub use 道具のパネルdef::道具のパネル;
pub use 道具のパネルの新しい値と求める操作def::道具のパネルの新しい値と求める操作;
pub use 道具の名乗りdef::{道具が働くパネル, 道具の名乗り};
pub use 道具の名乗りlistdef::{道具の名乗りList, 道具の名乗りListの生成Error};
pub use 道具の画面が組む部品::{インスペクターの項目を組む, モードのボタンを組む, モードのボタン列を組む, 棚のカードを組む, 道具を選ぶボタンを組む};
pub use 道具の設定def::道具の設定;
pub use 道具の設定の変更def::道具の設定の変更;
pub use 道具の識別子def::道具の識別子;
pub use 道具へ渡す操作def::道具へ渡す操作;
pub use 選んでいるものの操作def::選んでいるものの操作;
