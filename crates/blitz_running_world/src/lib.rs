#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! 動いている世界。ウインドウとイベントループを持たずに、1つのゲームの世界を、ストリーミング・描画束の台帳・時間進行・カメラの追従・天空・布とアニメーション時刻と一緒に1描画ずつ進め、描画の材料を貸す部品の集まりである。
//! このクレートは、ウインドウ・画面へ重ねるUI・表示の部品・起動引数・具体のゲームを知らない。Cargoの依存で、それを機械に守らせる。
//! 外部へ公開する型や関数は、このクレートルート（`lib.rs`）で `pub use` により再公開し、利用側は `blitz_running_world::名前` として参照する。内部の深いモジュールパスは外部から直接指定しない。
//! 起動引数の値の型(布の作り方・参照比較の題材の形・アニメーションのブレンド係数など)はこのクレートが持ち、起動引数を読む側が再公開して文字列からの解析だけを持つ。
//! 参照: `_doc/設計/試遊の境目の下ごしらえの実装の設計.md`「9. U3 の内側の設計」。

#[path = "draw_bundle_ledger.rs"]
mod draw_bundle_ledger;
#[path = "streaming.rs"]
mod streaming;
#[path = "visibility.rs"]
mod visibility;
#[path = "アニメーションのブレンド係数def.rs"]
mod アニメーションのブレンド係数def;
#[path = "ゲームの操作入力の蓄積def.rs"]
mod ゲームの操作入力の蓄積def;
#[path = "シーンの読み込み.rs"]
mod シーンの読み込み;
#[path = "スキンと布の入力の出どころdef.rs"]
mod スキンと布の入力の出どころdef;
#[path = "フレーム間隔計測def.rs"]
mod フレーム間隔計測def;
#[path = "プレイヤー位置源def.rs"]
mod プレイヤー位置源def;
#[path = "人物の箱の描画束def.rs"]
mod 人物の箱の描画束def;
#[path = "使うプレハブのread_error.rs"]
mod 使うプレハブのread_error;
#[path = "使うプレハブの読み込み.rs"]
mod 使うプレハブの読み込み;
#[path = "先に確保する標本の本数def.rs"]
mod 先に確保する標本の本数def;
#[path = "出したコピーの束の表def.rs"]
mod 出したコピーの束の表def;
#[path = "再生の構成値def.rs"]
mod 再生の構成値def;
#[path = "刻みを進める描画の入力を確定する.rs"]
mod 刻みを進める描画の入力を確定する;
#[path = "動いている世界def.rs"]
mod 動いている世界def;
#[path = "動いている世界error.rs"]
mod 動いている世界error;
#[path = "動いている世界の終了時の観測def.rs"]
mod 動いている世界の終了時の観測def;
#[path = "動いている世界の起動材料def.rs"]
mod 動いている世界の起動材料def;
#[path = "動いている世界の部品def.rs"]
mod 動いている世界の部品def;
#[path = "参照比較の題材の形def.rs"]
mod 参照比較の題材の形def;
#[path = "固定経路起動設定def.rs"]
mod 固定経路起動設定def;
#[path = "天空配線def.rs"]
mod 天空配線def;
#[path = "布のコンプライアンス指定def.rs"]
mod 布のコンプライアンス指定def;
#[path = "布の作り方def.rs"]
mod 布の作り方def;
#[path = "布の参照比較def.rs"]
mod 布の参照比較def;
#[path = "布の曲げのコンプライアンス指定def.rs"]
mod 布の曲げのコンプライアンス指定def;
#[path = "布の組み立て.rs"]
mod 布の組み立て;
#[path = "常駐する描画束の状態def.rs"]
mod 常駐する描画束の状態def;
#[path = "描画のセッション.rs"]
mod 描画のセッション;
#[path = "描画入力が借りる受け皿def.rs"]
mod 描画入力が借りる受け皿def;
#[path = "描画束の往復.rs"]
mod 描画束の往復;
#[path = "描画束の実破棄の振り分けdef.rs"]
mod 描画束の実破棄の振り分けdef;
#[path = "描画束の番号の割り当て.rs"]
mod 描画束の番号の割り当て;
#[path = "撮影の条件def.rs"]
mod 撮影の条件def;
#[path = "時間進行配線def.rs"]
mod 時間進行配線def;
#[path = "視点の配線def.rs"]
mod 視点の配線def;
#[path = "詳細段継ぎ目検査設定def.rs"]
mod 詳細段継ぎ目検査設定def;
#[path = "資源の配線def.rs"]
mod 資源の配線def;
#[path = "起動時に載せた世界の観測def.rs"]
mod 起動時に載せた世界の観測def;
#[path = "載せ直す起動時の描画束の材料def.rs"]
mod 載せ直す起動時の描画束の材料def;
#[path = "音の波形を読めないerror.rs"]
mod 音の波形を読めないerror;

pub use draw_bundle_ledger::描画束の台帳;
pub(crate) use draw_bundle_ledger::{描画束の出し入れ, 描画束の終了時の観測};
pub(crate) use streaming::ストリーミング進行の材料;
pub use streaming::{ストリーミングの中心の既定の取り方Kind, ストリーミングの構成値, ストリーミングの起動材料, ストリーミング要約};
pub(crate) use visibility::可視選択受け皿;
pub use visibility::選別のつまみ;
pub use アニメーションのブレンド係数def::アニメーションのブレンド係数;
pub use ゲームの操作入力の蓄積def::ゲームの操作入力の蓄積;
pub use シーンの読み込み::起動時シーンのプレイヤーの描画先;
pub(crate) use スキンと布の入力の出どころdef::アニメーション再生;
pub use スキンと布の入力の出どころdef::スキンと布の入力の出どころ;
pub use フレーム間隔計測def::{ウォームアップフレーム数, フレーム時間統計, フレーム間隔から統計を集計する, フレーム間隔計測};
pub use プレイヤー位置源def::プレイヤー位置源;
pub use 使うプレハブのread_error::使うプレハブのreadError;
pub use 先に確保する標本の本数def::先に確保する標本の本数;
pub use 再生の構成値def::{レンダラーの生成条件の確認Error, 再生の構成値, 天空の構成値};
pub use 刻みを進める描画の入力を確定する::刻みを進める描画の入力を確定する;
pub use 動いている世界def::動いている世界;
pub use 動いている世界error::動いている世界Error;
pub use 動いている世界の終了時の観測def::動いている世界の終了時の観測;
pub use 動いている世界の起動材料def::動いている世界の起動材料;
pub use 動いている世界の部品def::動いている世界の部品;
pub use 参照比較の題材の形def::参照比較の題材の形;
pub use 固定経路起動設定def::固定経路起動設定;
pub(crate) use 天空配線def::天空の終了時の観測;
pub use 天空配線def::{天空配線, 距離区分の分け方の根拠};
pub use 布のコンプライアンス指定def::布のコンプライアンス指定;
pub use 布の作り方def::{参照比較の床の下の固定点, 布の作り方};
pub use 布の参照比較def::布の参照比較;
pub use 布の曲げのコンプライアンス指定def::布の曲げのコンプライアンス指定;
pub(crate) use 布の組み立て::{try_布の作り方から構築する, 布の組み立てError, 布の組み立て物, 布プリセット};
pub use 描画のセッション::{ストリーミングを進めた描画, 刻みを進めた結果, 時計を進めた描画, 材料を貸している描画, 追加の視点の材料};
pub use 描画入力が借りる受け皿def::描画入力が借りる受け皿;
pub use 撮影の条件def::撮影の条件;
pub(crate) use 時間進行配線def::この描画の時間の進み;
pub use 時間進行配線def::{描画機会の番号, 時間進行配線};
pub use 視点の配線def::視点の配線;
pub use 詳細段継ぎ目検査設定def::詳細段継ぎ目検査設定;
pub use 資源の配線def::{
    チャンクの反映, 人物の名簿と台本の反映, 人物の箱の付け替えError, 公開済みの世界の組, 公開済みの世界の組のreadError, 公開済みの世界の組の反映の観測, 公開済みの世界の組の読み方, 台本の反映, 実行時アセットの反映Error, 資源の配線,
};
pub(crate) use 起動時に載せた世界の観測def::起動時に載せた世界の観測;
pub use 載せ直す起動時の描画束の材料def::載せ直す起動時の描画束の材料;
pub use 音の波形を読めないerror::音の波形を読めないError;

use 布の参照比較def::参照比較の題材;
use 布の組み立て::掴み写像;
