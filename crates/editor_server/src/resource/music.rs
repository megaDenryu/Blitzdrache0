//! 楽曲の型契約。楽曲エディターが打ち込む1曲ぶんを、素データ様式でブラウザとサーバーが共有する。
//!
//! テンポ・音量・ステップ数を素の数値と名前の格で持つのは、この層がserdeとJSONの直列化境界に接するためである。
//! 単位と値域を型で守る数学DDDは、境界の内側にあるブラウザの編集モデルが担う
//! (参照: `_doc/設計/ゲーム開発用エディター基盤.md`「判断8」、`_doc/設計/楽曲エディター.md`)。

#[path = "music/chord.rs"]
mod chord;
#[path = "music/コード進行def.rs"]
mod コード進行def;
#[path = "music/command.rs"]
mod command;
#[path = "music/instrument.rs"]
mod instrument;
#[path = "music/mixer.rs"]
mod mixer;
#[path = "music/楽曲の識別子.rs"]
mod 楽曲の識別子;
#[path = "music/音の並びdef.rs"]
mod 音の並びdef;
#[path = "music/pattern.rs"]
mod pattern;
#[path = "music/パターンの識別子.rs"]
mod パターンの識別子;
#[path = "music/パターンの名簿.rs"]
mod パターンの名簿;
#[path = "music/既定のコード進行def.rs"]
mod 既定のコード進行def;
#[cfg(test)]
#[path = "music/既定のコード進行tests.rs"]
mod 既定のコード進行tests;
#[path = "music/コード進行参照def.rs"]
mod コード進行参照def;
#[path = "music/進行の名簿.rs"]
mod 進行の名簿;
#[path = "music/section.rs"]
mod section;
#[path = "music/song.rs"]
mod song;
#[path = "music/track.rs"]
mod track;
#[path = "music/トラックの格子def.rs"]
mod トラックの格子def;
#[path = "music/値の範囲.rs"]
mod 値の範囲;
#[path = "music/version.rs"]
mod version;

pub use chord::{和音, 和音Kind};
pub use コード進行def::コード進行;
pub use command::{
    テンポを変える, トラックの楽器を変える, トラックの進行の割り当てを変える, トラックの音量を変える, パターンの小節数を変える, パターンの打点を全部消す, パターンの表示名を変える, パターンの進行を変える, パターンを削除する, パターンを追加する,
    ミキサー設定を変える, 打ち込みの対象, 打点を消す, 打点を置く, 曲の節を並べ替える, 曲の節を削除する, 曲の節を変える, 曲の節を挿入する, 曲の節を追加する, 楽曲の表示名を変える, 楽曲編集コマンド, 独自の進行を保存する, 独自の進行を削除する,
    範囲の打点を消す, 音を伸ばす,
};
pub use instrument::{打楽器Kind, 楽器};
pub use mixer::ミキサー設定;
pub use 楽曲の識別子::楽曲ID;
pub use 音の並びdef::音の並び;
pub use pattern::パターン;
pub use パターンの識別子::パターンID;
pub use 既定のコード進行def::{既定のコード進行, 既定のコード進行一覧};
pub use コード進行参照def::コード進行参照;
pub use section::曲の節;
pub use song::{楽曲, 楽曲の現在の形式版};
pub use track::{トラックKind, トラック定義};
pub use トラックの格子def::トラックの格子;
pub use 値の範囲::{
    テンポの上限, テンポの下限, パターンの小節数の上限, 和音の根音の上限, 和音の根音の下限, 和音の続くステップ数の上限, 和音の続くステップ数の下限, 小節あたりのステップ数, 新しいパターンの既定の小節数, 曲の節の繰り返し回数の上限,
    曲の節の繰り返し回数の下限, 遅延のステップ数の上限, 遅延のステップ数の下限, 音量と効果の比の上限, 音量と効果の比の下限, 音高番号の上限, 音高番号の下限,
};
pub use version::{楽曲の版の移行Error, 読み込んだ楽曲の版};
