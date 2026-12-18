//! @proof @contract @purpose @see 配置情報格納先: 1つの種類の配置情報を、開いている世界のファイルから読むメソッドと、その種類のコマンドを作るメソッドを持つトレイト。実装する型は、その種類の配置情報を世界のファイルから借りた値である。
//! 実装は、配置情報のフィールドを読むことと、その種類のコマンドの選択肢を作ることだけにする。後で derive マクロが同じ実装を配置情報の型から生成するとき、判断を写さずに済むためである。
//! 注意: 実装する型は、世界のファイルを借りる寿命のパラメータを1つだけ持ち(`建物の配置情報格納先<'ファイル>`)、クレートの根から再公開する。`配置情報の種類の一覧!` が生成するコードは、型を `$crate::<型の名前><'static>` の形で名指すためである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「種類ごとの配置情報格納先と拡張」。

use std::fmt::{Debug, Display};

use blitz_design::{MEntityIdentifier, MValueObject};
use blitz_editor_core::{インスペクターの欄, 欄の変更};

use crate::配置情報::配置情報;
use crate::{
    世界のファイル, 世界のファイルCommand, 世界のファイルのコマンドの確認Error, 画面に出す名前, 配置情報のTransform, 配置情報のコマンドの生成Error, 配置情報の回転, 配置情報の大きさ, 配置情報の欄の適用Error, 配置情報の種類の表示名
};

/// @proof @contract @purpose 配置情報格納先とは、1つの種類の配置情報を世界のファイルから読み、その種類のコマンドを作ると約束するトレイトのことである。
/// 注意: 配置情報を除く関連型はどれも寿命に依らない(`'static`)。選んでいる配置情報とTransformと欄の識別子は、パネルが何フレームも持つ値だからである。
pub trait 配置情報格納先<'ファイル>: Sized {
    /// @explain 一覧の見出しとインスペクターの種類の欄に出す、種類の表示名。
    const 種類の表示名: 配置情報の種類の表示名;

    /// @contract @explain 識別子の型。`Ord` は一覧で同じ名前の行を並べる順であり、`Display` はインスペクターの識別子の欄に出す表記である。
    type 識別子: MEntityIdentifier + Ord + Display + Debug + 'static;
    type 回転: 配置情報の回転 + 'static;
    type 大きさ: 配置情報の大きさ + 'static;
    /// @explain @contract 世界のファイルから読んだ1件の配置情報の型。ファイルから借りてよい。
    type 配置情報: 配置情報<識別子 = Self::識別子, 回転 = Self::回転, 大きさ = Self::大きさ> + 'ファイル;
    /// @contract 種類に固有の欄の識別子の型。固有の欄を持たない種類は `固有の欄なし` を選ぶ。
    type 固有の欄の識別子: MValueObject + Debug + 'static;

    fn from世界のファイル(ファイル: &'ファイル 世界のファイル) -> Self;

    fn 配置情報list(&self) -> Vec<Self::配置情報>;

    /// @explain 識別子が指す配置情報。無ければ無い。
    fn find配置情報(&self, 識別子: &Self::識別子) -> Option<Self::配置情報>;

    /// @explain @contract 識別子が指す配置情報のTransformを置き換えるコマンド。種類ごとの条件(建物のチャンクの外など)に当たれば、そのコマンドの検査の失敗を返す。
    fn try_transformを置き換えるコマンドを作る(
        &self, 識別子: &Self::識別子, transform: 配置情報のTransform<Self::回転, Self::大きさ>
    ) -> Result<世界のファイルCommand, 世界のファイルのコマンドの確認Error>;

    fn try_名前を置き換えるコマンドを作る(&self, 識別子: &Self::識別子, 名前: 画面に出す名前) -> Result<世界のファイルCommand, 世界のファイルのコマンドの確認Error>;

    /// @explain 種類に固有の値のインスペクターの欄のList。既定は欄なしである。
    fn 固有の欄list(&self, _配置情報: &Self::配置情報) -> Vec<インスペクターの欄<Self::固有の欄の識別子>> {
        Vec::new()
    }

    /// @explain @contract 種類に固有の欄の変更から作るコマンド。既定は「その種類は固有の欄を持たない」失敗である。
    fn try_固有の欄の変更からコマンドを作る(&self, _識別子: &Self::識別子, _変更: &欄の変更<Self::固有の欄の識別子>) -> Result<世界のファイルCommand, 配置情報のコマンドの生成Error> {
        Err(配置情報の欄の適用Error::固有の欄なし.into())
    }
}
