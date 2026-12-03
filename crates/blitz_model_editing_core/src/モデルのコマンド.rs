//! モデルのコマンド: 1つの形の層の積み重ねを変える1回の操作(`形Command`)と、モデル全体の値(モデルの骨格・名前付きの画像Map・材質Map)を変える1回の操作(`モデル全体の値Command`)、およびそれぞれの `確かめた適用` と取り消しの材料に使う `形の書き換え` と `モデル全体の値の書き換え`、その部品の `積み重ねの書き換え`、コマンドを受け付けない理由を定義する。2つのコマンドは、書き換える物で分ける。
//! 層を足す・元の形の層を変える・操作の層の数値を変える・層を消すコマンドは、層の積み重ねの確認を通す。手動編集の層・スキンウェイト・シェイプキー・UV・材質の層のコマンドは形の種類ごとの編集先で、骨・画像・材質のコマンドはモデル全体の値の種類ごとの編集先で確認する。確認では、断る理由か書き換えを返す。
//! 層を足すときは、スキンの層がモデルの骨格に無い骨を指していれば断り、材質の層が材質Mapに無い材質を指していれば断る。骨を消すときは、その骨を指す全部の形のスキンの層を同じ書き換えの中で書き換える。
//! 書き換えを適用すると、逆の書き換えが得られる。取り消しは逆の書き換えを当てるだけであり、コマンドの種類を知らない。「箱へ操作を足す」コマンドの確認では、箱の操作の書き換え(末尾への差し込み・最後の操作の削除・最後の操作の置き換え)を作る。
//! `モデルCommand` と `モデルの書き換え` と `モデルのコマンドの確認Error` は、`モデルのファイル` が確認の入口で2つのコマンドへ振り分けるあいだだけ使う。
//! 参照: `_doc/設計/モデル編集の道具の第1段の実装の設計.md` の判断A4・A6、`_doc/設計/モデル編集の道具の骨格とスキンウェイト/任務1aの設計.md` の判断9、`_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md` の契約2。

#[path = "モデルのコマンド/uvのコマンドの確認errordef.rs"]
mod uvのコマンドの確認errordef;
#[path = "モデルのコマンド/シェイプキーのコマンドの確認errordef.rs"]
mod シェイプキーのコマンドの確認errordef;
#[path = "モデルのコマンド/スキンウェイトのコマンドの確認errordef.rs"]
mod スキンウェイトのコマンドの確認errordef;
#[path = "モデルのコマンド/モデルcommanddef.rs"]
mod モデルcommanddef;
#[path = "モデルのコマンド/モデルのuvcommanddef.rs"]
mod モデルのuvcommanddef;
#[path = "モデルのコマンド/モデルのコマンドの確認errordef.rs"]
mod モデルのコマンドの確認errordef;
#[path = "モデルのコマンド/モデルのシェイプキーcommanddef.rs"]
mod モデルのシェイプキーcommanddef;
#[path = "モデルのコマンド/モデルのスキンウェイトcommanddef.rs"]
mod モデルのスキンウェイトcommanddef;
#[path = "モデルのコマンド/モデルの書き換えdef.rs"]
mod モデルの書き換えdef;
#[path = "モデルのコマンド/モデルの材質commanddef.rs"]
mod モデルの材質commanddef;
#[path = "モデルのコマンド/モデルの材質のコマンドの確認errordef.rs"]
mod モデルの材質のコマンドの確認errordef;
#[path = "モデルのコマンド/モデルの材質の層commanddef.rs"]
mod モデルの材質の層commanddef;
#[path = "モデルのコマンド/モデルの画像commanddef.rs"]
mod モデルの画像commanddef;
#[path = "モデルのコマンド/モデルの画像のコマンドの確認errordef.rs"]
mod モデルの画像のコマンドの確認errordef;
#[path = "モデルのコマンド/モデルの骨格のコマンドの確認errordef.rs"]
mod モデルの骨格のコマンドの確認errordef;
#[path = "モデルのコマンド/モデル全体の値commanddef.rs"]
mod モデル全体の値commanddef;
#[path = "モデルのコマンド/モデル全体の値のコマンドの確認errordef.rs"]
mod モデル全体の値のコマンドの確認errordef;
#[path = "モデルのコマンド/モデル全体の値の書き換えdef.rs"]
mod モデル全体の値の書き換えdef;
#[path = "モデルのコマンド/モデル全体の値の置き換えdef.rs"]
mod モデル全体の値の置き換えdef;
#[path = "モデルのコマンド/層の積み重ねのコマンドの確認.rs"]
mod 層の積み重ねのコマンドの確認;
#[path = "モデルのコマンド/層を動かすコマンドの確認.rs"]
mod 層を動かすコマンドの確認;
#[path = "モデルのコマンド/形commanddef.rs"]
mod 形commanddef;
#[path = "モデルのコマンド/形のコマンドの確認errordef.rs"]
mod 形のコマンドの確認errordef;
#[path = "モデルのコマンド/形の書き換えdef.rs"]
mod 形の書き換えdef;
#[path = "モデルのコマンド/骨を消すコマンドのスキンの層の置き換え.rs"]
mod 骨を消すコマンドのスキンの層の置き換え;

#[path = "モデルのコマンド/材質の層のコマンドの確認errordef.rs"]
mod 材質の層のコマンドの確認errordef;
#[path = "モデルのコマンド/積み重ねの書き換えdef.rs"]
mod 積み重ねの書き換えdef;
#[path = "モデルのコマンド/箱の操作の書き換えdef.rs"]
mod 箱の操作の書き換えdef;

pub use モデルcommanddef::モデルCommand;
pub use モデルのuvcommanddef::モデルのUVCommand;
pub use モデルのコマンドの確認errordef::モデルのコマンドの確認Error;
pub use モデルのシェイプキーcommanddef::モデルのシェイプキーCommand;
pub use モデルのスキンウェイトcommanddef::モデルのスキンウェイトCommand;
pub use モデルの書き換えdef::モデルの書き換え;
pub use モデルの材質commanddef::モデルの材質Command;
pub use モデルの材質の層commanddef::モデルの材質の層Command;
pub use モデルの画像commanddef::モデルの画像Command;
pub use モデル全体の値commanddef::モデル全体の値Command;
pub use モデル全体の値のコマンドの確認errordef::モデル全体の値のコマンドの確認Error;
pub use モデル全体の値の書き換えdef::モデル全体の値の書き換え;
pub(crate) use モデル全体の値の置き換えdef::モデル全体の値の置き換え;
pub use 形commanddef::形Command;
pub use 形のコマンドの確認errordef::形のコマンドの確認Error;
pub use 形の書き換えdef::形の書き換え;
pub use 積み重ねの書き換えdef::積み重ねの書き換え;
pub(crate) use 箱の操作の書き換えdef::箱の操作の書き換え;

pub use uvのコマンドの確認errordef::UVのコマンドの確認Error;
pub use シェイプキーのコマンドの確認errordef::シェイプキーのコマンドの確認Error;
pub use スキンウェイトのコマンドの確認errordef::スキンウェイトのコマンドの確認Error;
pub use モデルの材質のコマンドの確認errordef::モデルの材質のコマンドの確認Error;
pub use モデルの画像のコマンドの確認errordef::モデルの画像のコマンドの確認Error;
pub use モデルの骨格のコマンドの確認errordef::モデルの骨格のコマンドの確認Error;
pub use 材質の層のコマンドの確認errordef::材質の層のコマンドの確認Error;
