//! @explain @see 編集資源と操作コマンドの型契約。ts-rsの生成元であり、検証をメソッドで持つ。
//! 参照: `_doc/設計/ゲーム開発用エディター基盤.md`「層の定義」サーバー側の型契約層。

#[path = "resource/building.rs"]
mod building;
#[path = "resource/command.rs"]
mod command;
#[path = "resource/grid.rs"]
mod grid;
#[path = "resource/music.rs"]
mod music;
#[path = "resource/position.rs"]
mod position;
#[path = "resource/チャンクの座標.rs"]
mod チャンクの座標;
#[path = "resource/チャンクの構造.rs"]
mod チャンクの構造;
#[path = "resource/チャンクの構造の版.rs"]
mod チャンクの構造の版;
#[path = "resource/チャンクの道路def.rs"]
mod チャンクの道路def;
#[path = "resource/マテリアル台帳def.rs"]
mod マテリアル台帳def;
#[path = "resource/マテリアル定義def.rs"]
mod マテリアル定義def;
#[path = "resource/世界の区画割りdef.rs"]
mod 世界の区画割りdef;
#[path = "resource/大域世界構造def.rs"]
mod 大域世界構造def;
#[path = "resource/大域世界構造の版.rs"]
mod 大域世界構造の版;
#[path = "resource/層割当def.rs"]
mod 層割当def;
#[path = "resource/平面の位置def.rs"]
mod 平面の位置def;
#[path = "resource/広域道路def.rs"]
mod 広域道路def;
#[path = "resource/建物の格子def.rs"]
mod 建物の格子def;
#[path = "resource/建物外形カタログdef.rs"]
mod 建物外形カタログdef;
#[path = "resource/建物定義の識別子.rs"]
mod 建物定義の識別子;
#[path = "resource/散布の個体def.rs"]
mod 散布の個体def;
#[path = "resource/散布の設定def.rs"]
mod 散布の設定def;
#[path = "resource/数値の確認.rs"]
mod 数値の確認;
#[path = "resource/文字列の確認.rs"]
mod 文字列の確認;
#[path = "resource/検証error.rs"]
mod 検証error;
#[path = "resource/等高線def.rs"]
mod 等高線def;
#[path = "resource/粗マスの塗りdef.rs"]
mod 粗マスの塗りdef;
#[path = "resource/見下ろし図の下書きdef.rs"]
mod 見下ろし図の下書きdef;

pub use building::建物の配置;
pub use command::{
    地表材質層, 建物を削除する, 建物を移動する, 建物を配置する, 建物基礎を平坦化する, 急勾配を岩肌へベイクする, 散布設定を変更する, 材質の筆致, 等高線から高さ場を生成する, 等高線を削除する, 等高線を変更する, 等高線を追加する,
    粗マスから地形を生成する, 粗マスを塗る, 編集コマンド, 造成筆致, 造成筆致Kind, 道路に合わせて切土盛土する, 道路を削除する, 道路を追加する, 道路下を泥へベイクする, 道路対象, 道路点を削除する, 道路点を挿入する, 道路点を移動する, 道路点を追加する,
    高さ場から等高線を導く, 高さ場から粗マスを導く,
};
pub use grid::{チャンクの高さ編集, マザーハイトマップ, 地表材質の重み};
pub use music::楽曲の版の移行Error;
pub(crate) use music::読み込んだ楽曲の版;
pub use music::{
    コード進行, コード進行参照, テンポの上限, テンポの下限, テンポを変える, トラックKind, トラックの格子, トラックの楽器を変える, トラックの進行の割り当てを変える, トラックの音量を変える, トラック定義, パターン, パターンID, パターンの小節数の上限,
    パターンの小節数を変える, パターンの打点を全部消す, パターンの表示名を変える, パターンの進行を変える, パターンを削除する, パターンを追加する, ミキサー設定, ミキサー設定を変える, 和音, 和音Kind, 和音の根音の上限, 和音の根音の下限,
    和音の続くステップ数の上限, 和音の続くステップ数の下限, 小節あたりのステップ数, 打ち込みの対象, 打楽器Kind, 打点を消す, 打点を置く, 新しいパターンの既定の小節数, 既定のコード進行, 既定のコード進行一覧, 曲の節, 曲の節の繰り返し回数の上限,
    曲の節の繰り返し回数の下限, 曲の節を並べ替える, 曲の節を削除する, 曲の節を変える, 曲の節を挿入する, 曲の節を追加する, 楽器, 楽曲, 楽曲ID, 楽曲の現在の形式版, 楽曲の表示名を変える, 楽曲編集コマンド, 独自の進行を保存する, 独自の進行を削除する,
    範囲の打点を消す, 遅延のステップ数の上限, 遅延のステップ数の下限, 音の並び, 音を伸ばす, 音量と効果の比の上限, 音量と効果の比の下限, 音高番号の上限, 音高番号の下限,
};
pub use position::位置3次元;
pub use チャンクの座標::チャンク座標;
pub use チャンクの構造::チャンク構造;
pub use チャンクの構造の版::チャンク構造移行Error;
pub(crate) use チャンクの構造の版::読み込んだチャンク構造の版;
pub use チャンクの道路def::チャンクの道路;
pub use マテリアル台帳def::マテリアル台帳;
pub use マテリアル定義def::マテリアル定義;
pub use 世界の区画割りdef::世界の区画割り;
pub use 大域世界構造def::大域世界構造;
pub use 大域世界構造の版::読み込んだ大域世界構造の版;
pub use 層割当def::層割当;
pub use 平面の位置def::平面の位置;
pub use 広域道路def::広域道路;
pub use 建物の格子def::{
    はめ口の値, 升目の宣言, 升目の屋根, 升目の床, 升目の座標, 升目の複体, 壁Kind, 壁の外面の飾り, 建物の格子, 建物の格子の一覧項目, 建物の格子の現在の形式版, 建物の格子の装飾
};
pub use 建物外形カタログdef::{ベイ構造, 建物の入口方向, 建物の外接箱, 建物外形カタログ, 建物外形カタログreadError, 建物外形カタログの現在の形式版, 建物外形定義, 建物定義の用途};
pub use 建物定義の識別子::建物定義ID;
pub use 散布の個体def::散布の個体;
pub use 散布の設定def::散布の設定;
pub use 検証error::資源の確認Error;
pub use 等高線def::等高線;
pub use 粗マスの塗りdef::粗マスの塗り;
pub use 見下ろし図の下書きdef::{既定の粗マスの一辺の升目数, 見下ろし図の下書き};
