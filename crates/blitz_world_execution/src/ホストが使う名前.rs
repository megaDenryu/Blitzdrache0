//! @purpose ウインドウとイベントループを持つホストが、世界実行を組み立てて進めるための公開の名前。

// @purpose 世界実行の入口の全メソッドを実装するホスト側の包みが、下位のクレートへ直接依存せず署名を書けるようにする。
pub use blitz_engine::高さ場::高さ場のreadError;
pub use blitz_engine::{アセットの識別子の表記, カタログ};
pub use blitz_game::確定済みの操作入力;
pub use blitz_math::{ラジアン, 大域ワールド位置, 秒};
pub use blitz_render::フレーム描画入力def::動く個体の大域の位置と向きの指定;
pub use blitz_render::{動く個体の宣言, 描画束ID, 描画束の中の対象};

pub use crate::ゲームのdllの入口def::{ゲームのDLLの入口, ゲームのDLLの入口の公開名, ゲームのDLLの入口の関数};
pub use crate::ゲームの操作入力の受け取りkind::ゲームの操作入力の受け取りKind;
pub use crate::ゲーム操作の適用::ゲーム操作の適用の方式;
pub use crate::ゲーム画面の表示内容def::{ゲーム画面の板, ゲーム画面の板の名前, ゲーム画面の板の配置, ゲーム画面の行, ゲーム画面の表示内容};
pub use crate::世界実行def::contract::{
    この描画のカメラの入力, カメラの系統, カメラの計器, ゲームへ渡す人物の名簿と台本, ゲームへ渡す人物の名簿と台本のreadError, ゲーム用高さ場, ゲーム進行の要約, 世界の形を尋ねる口の実装Error, 人物の名簿と台本の差し替えの準備,
    件数別の刻みの所要時間の要約, 刻みが見た世界の形の版の要約, 刻みの所要時間の要約, 刻み入力, 刻み結果, 問い合わせ件数の要約, 描画供給, 直前の刻みの移動, 直前の描画のカメラ, 移動とカメラの計器, 移動の計器, 表示距離の指示,
    読込済みチャンクの形の出どころ,
};
pub use crate::世界実行def::ゲームの報告行def::ゲームの報告行;
pub use crate::世界実行def::{ゲーム更新の刻みの長さ, 世界実行, 世界実行の入口, 遊ばない起動の世界実行};
pub use crate::再生の選択肢list::再生の選択肢List;
pub use crate::再生の選択肢listの生成error::再生の選択肢Listの生成Error;
pub use crate::再生の選択肢の名前def::再生の選択肢の名前;
pub use crate::再生の選択肢の名前の生成error::再生の選択肢の名前の生成Error;
pub use crate::再生の選択肢の検索error::再生の選択肢の検索Error;
pub use crate::再生の選択肢の項目def::再生の選択肢の項目;
pub use crate::出したコピーの表def::{コピーの置き場所, コピーを出す要求, 出したコピー, 出したコピーのハンドル, 出し入れの要求, 出し入れの要求List, 読んだ実行用のプレハブ};
pub use crate::刻み数ぶんの固定刻みを回す::try_刻み数ぶんの固定刻みを回す;
pub use crate::動く個体の描画先def::動く個体の描画先;
pub use crate::声の再生の指示def::{声の再生の指示, 声を出した回};
pub use crate::操作入力の分配::刻みごとの操作入力;
pub use crate::時間def::{固定刻みの番号, 固定刻みの番号の持ち主, 固定刻みの進め方, 実時間の蓄積器, 描画補間の割合, 時間進行の構成値, 正の刻みの本数, 進める刻み数};
pub use crate::見せる名前の生成error::見せる名前の生成Error;
pub use crate::見せる欄def::{見せる欄, 見せる欄の値, 見せる欄の名前, 見せる欄の指し先, 見せる欄の書き換えの可否Kind, 見せる番号, 見せる選択肢, 見せる選択肢の生成Error};
pub use crate::見せる欄への書き込みcommand::{見せる欄への書き込みCommand, 見せる欄への書き込みError};
pub use crate::見せる物def::{見せる物, 見せる物List, 見せる物Listの生成Error, 見せる物の名前, 見せる物の生成Error};
pub use crate::遊べる世界kind::遊べる世界Kind;
