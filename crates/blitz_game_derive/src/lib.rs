//! @explain @purpose @contract @see @external @coupled ゲームの物の型・ゲームのコンポーネント・欄の選択肢の derive。ゲームのコードが struct と enum に付け、振る舞いのクレートの trait の実装と、目録に載せる型の宣言を返す実装を生成する。
//!
//! 差し込み口に使う trait には `ゲームの物のtrait` 属性を付け、ゲームの物の型は `実装するtrait` 属性にそのパスを並べる。
//! 目録の側の実装は、展開先(ゲームのクレート)の `#[cfg(feature = "editor")]` で囲み、配布するゲームのビルドに入れない(契約B5)。手続きマクロはファイルを書かない。
//! 手続きマクロは字句しか見ることができないため、欄の型が返す値の種類と既定値は、欄の型の trait(目録のクレートの `目録に書く欄の型`)のメソッドで返させる。範囲・旧名・結び方は属性で、任意の欄は `Option` で書く。
//! 誤った書き方(識別子が無い・未対応の属性の中身・対応しない欄の型・名前の重なり・単位の無い小数・未対応の単位)は、原因の字句を指すコンパイルエラーにする。欄の型が trait を実装していない誤りは、展開した実装の中でコンパイラが欄の型を指して示す。
//! 書き方の例は `crates/blitz_game_rules/src/見本.rs` にある。
//!
//! derive を使うクレート(展開先)の前提は次の3つである。
//! - 展開した実装は `::blitz_component_behavior::…` と `::blitz_game_catalog::…` をクレートの名前から始まる絶対パスで参照する。そのため展開先は、振る舞いのクレート(`blitz_component_behavior`)に直接依存し、`editor` という名前の feature で目録のクレート(`blitz_game_catalog`)を有効にする。feature の名前が違うと、目録の側の実装がビルドされない。
//! - 見本(`blitz_game_rules` の `見本`)は、derive の展開の検査を兼ねる。目録の側の実装は feature editor を付けたときだけビルドされるので、見本は feature editor を付けてビルドする(`cargo xtask verify` の静的解析の段階が付ける)。
//! - 範囲の属性で長さと角度の端を指定するときは単位を付ける(`2メートル`・`90度`・`1.5ラジアン`)。番号の端は単位を付けない整数で書く。単位が欄の値の種類に合うかと、度からラジアンへの変換は、目録のクレートが受け持つ。
//!
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断11、`_doc/設計/パーツとゲームの物の木の実装/任務Bの作戦と境目の契約.md` の契約B5。

#![forbid(unsafe_code)]

#[path = "ゲームのコンポーネントの字句def.rs"]
mod ゲームのコンポーネントの字句def;
#[path = "ゲームの物のtraitの属性def.rs"]
mod ゲームの物のtraitの属性def;
#[path = "ゲームの物の型の字句def.rs"]
mod ゲームの物の型の字句def;
#[path = "字句の読み取り.rs"]
mod 字句の読み取り;
#[path = "欄の選択肢の字句def.rs"]
mod 欄の選択肢の字句def;

use proc_macro::TokenStream;
use syn::{DeriveInput, parse_macro_input};

use ゲームのコンポーネントの字句def::ゲームのコンポーネントの字句;
use ゲームの物の型の字句def::ゲームの物の型の字句;
use 欄の選択肢の字句def::欄の選択肢の字句;

/// @explain @contract ゲームのコンポーネントの derive。名前の付いた欄を持つ struct に付ける。
///
/// struct には `#[不変の識別子("…")]` を1つ書く。欄の型は目録のクレートの `目録に書く欄の型` を実装する型にし、欄には `#[旧名("…")]`(いくつでも)と `#[範囲(下限 = 数, 上限 = 数)]` を書ける。範囲の長さと角度の数には単位を付ける(`#[範囲(下限 = 0度, 上限 = 90度)]`)。
#[proc_macro_derive(ゲームのコンポーネント, attributes(不変の識別子, 旧名, 範囲))]
pub fn ゲームのコンポーネントの実装を作る(入力: TokenStream) -> TokenStream {
    let 入力 = parse_macro_input!(入力 as DeriveInput);
    ゲームのコンポーネントの字句::try_from入力(&入力).map_or_else(syn::Error::into_compile_error, |字句| 字句.toトークン列()).into()
}

/// @explain @contract ゲームの物の型の derive。名前の付いた欄を持つ struct に付ける。
///
/// struct には `#[不変の識別子("…")]` を1つ書く。欄の型が欄の種類を決める。ゲームのコンポーネントの型なら自分の値、`部分木から集めた物のハンドル<コンポーネント>` なら部分木から集めた物、`ゲームの物のハンドル<型>` なら、欄の属性 `#[入れ子]` で入れ子のゲームの物、`#[エディターで結ぶ]` でエディターで結ぶ参照である。`Option` で包んだ欄は任意の欄になる。欄には `#[旧名("…")]` も書ける。
/// 型の実装する trait は `#[実装するtrait(モジュール::trait名)]` にパスで並べる。末尾の trait 名と同じ場所から、属性が生成したマーカーの型を参照できるようにする。
#[proc_macro_derive(ゲームの物の型, attributes(不変の識別子, 旧名, 入れ子, エディターで結ぶ, 実装するtrait))]
pub fn ゲームの物の型の実装を作る(入力: TokenStream) -> TokenStream {
    let 入力 = parse_macro_input!(入力 as DeriveInput);
    ゲームの物の型の字句::try_from入力(&入力).map_or_else(syn::Error::into_compile_error, |字句| 字句.toトークン列()).into()
}

/// @explain 差し込み口の条件に使う trait に `#[ゲームの物のtrait(不変の識別子 = "…", 名前 = "…")]` を付ける。
#[proc_macro_attribute]
pub fn ゲームの物のtrait(属性: TokenStream, 入力: TokenStream) -> TokenStream {
    ゲームの物のtraitの属性def::try_ゲームの物のtraitを展開する(属性.into(), 入力.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}

/// @explain @contract 欄の選択肢の derive。中身を持たない選択肢だけの enum に付け、目録の選択肢の欄の型にする。
///
/// 選択肢の名前は Rust の選択肢の名前であり、既定値の選択肢1つに `#[既定値]` を書く。
#[proc_macro_derive(欄の選択肢, attributes(既定値))]
pub fn 欄の選択肢の実装を作る(入力: TokenStream) -> TokenStream {
    let 入力 = parse_macro_input!(入力 as DeriveInput);
    欄の選択肢の字句::try_from入力(&入力).map_or_else(syn::Error::into_compile_error, |字句| 字句.toトークン列()).into()
}
