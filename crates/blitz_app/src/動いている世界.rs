//! 動いている世界の木の根。ウインドウとイベントループを持たずに、1つのゲームの世界を1描画ずつ進める部品の木である。
//! 木の中のコードは`crate::動いている世界`の外の`crate::`を使わず、ウインドウと画面へ重ねるUIと表示の部品を使わない。木の外のコードは木の型へ`impl`を書かない。
//! 木の外へ見せる名前は、この根が`pub(crate) use`で再公開し、木の外は`crate::動いている世界::名前`だけで使う。木の中の深いパスは木の外が書かない。
//! 起動引数の値の型(布の作り方・参照比較の題材の形・アニメーションのブレンド係数など)は木が持ち、`cli`が再公開して文字列からの解析だけを持つ。
//! 参照: `_doc/設計/試遊の境目の下ごしらえの実装の設計.md`「9. U3 の内側の設計」。

#[path = "動いている世界/draw_bundle_ledger.rs"]
mod draw_bundle_ledger;
#[path = "動いている世界/persistent_bundles.rs"]
mod persistent_bundles;
#[path = "動いている世界/streaming.rs"]
mod streaming;
#[path = "動いている世界/visibility.rs"]
mod visibility;
#[path = "動いている世界/アニメーションのブレンド係数def.rs"]
mod アニメーションのブレンド係数def;
#[path = "動いている世界/シーンの読み込み.rs"]
mod シーンの読み込み;
#[path = "動いている世界/スキンと布の入力の出どころdef.rs"]
mod スキンと布の入力の出どころdef;
#[path = "動いている世界/フレーム間隔計測def.rs"]
mod フレーム間隔計測def;
#[path = "動いている世界/プレイヤー位置源def.rs"]
mod プレイヤー位置源def;
#[path = "動いている世界/動いている世界def.rs"]
mod 動いている世界def;
#[path = "動いている世界/動いている世界errordef.rs"]
mod 動いている世界errordef;
#[path = "動いている世界/動いている世界の終了時の観測def.rs"]
mod 動いている世界の終了時の観測def;
#[path = "動いている世界/動いている世界の起動材料def.rs"]
mod 動いている世界の起動材料def;
#[path = "動いている世界/動いている世界の部品def.rs"]
mod 動いている世界の部品def;
#[path = "動いている世界/参照比較の題材の形def.rs"]
mod 参照比較の題材の形def;
#[path = "動いている世界/固定経路起動設定def.rs"]
mod 固定経路起動設定def;
#[path = "動いている世界/天空配線def.rs"]
mod 天空配線def;
#[path = "動いている世界/布のコンプライアンス指定def.rs"]
mod 布のコンプライアンス指定def;
#[path = "動いている世界/布の作り方def.rs"]
mod 布の作り方def;
#[path = "動いている世界/布の参照比較def.rs"]
mod 布の参照比較def;
#[path = "動いている世界/布の曲げのコンプライアンス指定def.rs"]
mod 布の曲げのコンプライアンス指定def;
#[path = "動いている世界/布の構築.rs"]
mod 布の構築;
#[path = "動いている世界/描画のセッション.rs"]
mod 描画のセッション;
#[path = "動いている世界/描画入力が借りる受け皿def.rs"]
mod 描画入力が借りる受け皿def;
#[path = "動いている世界/描画束の往復.rs"]
mod 描画束の往復;
#[path = "動いている世界/載せ直す起動時の描画束の材料def.rs"]
mod 載せ直す起動時の描画束の材料def;
#[path = "動いている世界/時間進行配線def.rs"]
mod 時間進行配線def;
#[path = "動いている世界/標本容量def.rs"]
mod 標本容量def;
#[path = "動いている世界/視点の配線def.rs"]
mod 視点の配線def;
#[path = "動いている世界/詳細段継ぎ目検査設定def.rs"]
mod 詳細段継ぎ目検査設定def;
#[path = "動いている世界/資源の配線def.rs"]
mod 資源の配線def;
#[path = "動いている世界/起動時に載せた世界の観測def.rs"]
mod 起動時に載せた世界の観測def;

pub(crate) use アニメーションのブレンド係数def::アニメーションのブレンド係数;
pub(crate) use draw_bundle_ledger::{描画束の出し入れ, 描画束の台帳, 描画束の終了時の観測};
pub(crate) use streaming::{ストリーミングの中心の既定の取り方Kind, ストリーミングの構成値, ストリーミングの起動材料, ストリーミング進行の材料, ストリーミング要約};
pub(crate) use visibility::{可視選択受け皿, 選別のつまみ};
pub(crate) use シーンの読み込み::起動時シーンのプレイヤーの描画先;
pub(crate) use スキンと布の入力の出どころdef::{アニメーション再生, スキンと布の入力の出どころ};
pub(crate) use フレーム間隔計測def::{ウォームアップフレーム数, フレーム時間統計, フレーム間隔から統計を集計する, フレーム間隔計測};
pub(crate) use プレイヤー位置源def::プレイヤー位置源;
pub(crate) use 動いている世界errordef::動いている世界Error;
pub(crate) use 参照比較の題材の形def::参照比較の題材の形;
pub(crate) use 天空配線def::{天空の終了時の観測, 天空配線, 距離区分の分け方の根拠};
pub(crate) use 固定経路起動設定def::固定経路起動設定;
pub(crate) use 布のコンプライアンス指定def::布のコンプライアンス指定;
pub(crate) use 布の作り方def::{参照比較の床の下の固定点, 布の作り方};
pub(crate) use 布の参照比較def::布の参照比較;
pub(crate) use 布の曲げのコンプライアンス指定def::布の曲げのコンプライアンス指定;
pub(crate) use 布の構築::{布プリセット, 布の構築Error, 布の構築物, try_布の作り方から構築する};
pub(crate) use 資源の配線def::{公開済みの世界の組, 実行時アセットの反映Error, 資源の配線, 起動時シーンの更新};
pub(crate) use 時間進行配線def::{この描画の時間の進み, 時間進行配線, 描画機会の番号};
pub(crate) use 標本容量def::標本容量;
pub(crate) use 視点の配線def::視点の配線;
pub(crate) use 詳細段継ぎ目検査設定def::詳細段継ぎ目検査設定;
pub(crate) use 動いている世界def::動いている世界;
pub(crate) use 動いている世界の部品def::動いている世界の部品;
pub(crate) use 動いている世界の起動材料def::動いている世界の起動材料;
pub(crate) use 動いている世界の終了時の観測def::動いている世界の終了時の観測;
pub(crate) use 描画のセッション::{刻みを進めた結果, ストリーミングを進めた描画, 時計を進めた描画, 材料を貸している描画};
pub(crate) use 描画入力が借りる受け皿def::描画入力が借りる受け皿;
pub(crate) use 載せ直す起動時の描画束の材料def::載せ直す起動時の描画束の材料;
pub(crate) use 起動時に載せた世界の観測def::起動時に載せた世界の観測;

use 布の参照比較def::参照比較の題材;
use 布の構築::掴み写像;
