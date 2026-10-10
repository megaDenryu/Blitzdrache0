//! 共通設計語彙。Rust上の型が設計上何として解釈されるか(データの役割: 状態・状態遷移が受け取る命令(コマンドと命令の組)・イベント・規則・解釈前の入力(生入力と中間入力)・観測結果。存在の分類: 値オブジェクト・エンティティ・
//! エンティティ識別子。変更可能性: 不変エンティティ・可変エンティティ。関数境界の役割: 必須入力の束と任意の設定の束と評価の排他的な帰結)を宣言するためのマーカーと、射影・解釈・状態遷移(と、形を縮めた状態遷移と、問い合わせを伴う状態遷移と評価)とステートマシンを通さない書き換えという関数の役割を表す境界付きの newtype と、状態遷移の戻り値の形を固定する意味型だけを持つ。
//!
//! このクレートはドメインの語彙を1つも持たない。判定の基準は「その型が何について語るか」である。
//! プログラムについて語る(型が設計上どの役割かを言う)ものは `blitz_design` に置く。
//! シミュレーションについて語る(時間尺度・物理小刻み等)ものは `blitz_sim` に置く。
//! Esca世界について語る(旅行者・区域等)ものは `blitz_esca` に置く。
//!
//! 注意: このクレートは何にも依存しない最下層である。依存の向きは `xtask/src/conform/dependency_whitelist/ledger.rs` の
//! 白リストが機械で強制する。マーカーが課す法則のうち、`M不変Data` の `Clone` と、各役割(`MModelState`・`MStateMachineCommandInput`・`MCommand`・`MCommandTuple`・`MModelEvent`・`MStateMachineReadOnlyInput`・`MUninterpretedInput`・`MRawInput`・`MNormalizedInput`・`M観測結果`)の
//! `M不変Data` 実装と、関数の役割の型引数の境界(境界付きの newtype であり、型を使った時点でコンパイラが強制する。迂回できる書き方は無い)はコンパイラが強制し、
//! 残りの法則は `cargo xtask conform` の設計オントロジーの検査が見る。
//! 参照: `_doc/設計/設計オントロジー.md`。

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "関数の役割.rs"]
mod 関数の役割;
#[path = "ステートマシンを通さない書き換え関数.rs"]
mod ステートマシンを通さない書き換え関数;
#[path = "出来事も失敗も無い状態遷移関数.rs"]
mod 出来事も失敗も無い状態遷移関数;
#[path = "問い合わせを伴う関数.rs"]
mod 問い合わせを伴う関数;
#[path = "状態遷移関数.rs"]
mod 状態遷移関数;
#[path = "設計解釈マーカー.rs"]
mod 設計解釈マーカー;

pub use 関数の役割::{M射影関数, M解釈関数};
pub use ステートマシンを通さない書き換え関数::Mステートマシンを通さない書き換え関数;
pub use 出来事も失敗も無い状態遷移関数::{Mコマンドで決まる状態遷移関数, M読むだけの入力で決まる状態遷移関数, M読むだけの入力とParameterで決まる状態遷移関数};
pub use 問い合わせを伴う関数::{
    M問い合わせを伴う状態遷移関数, M問い合わせを伴う評価関数, M読むだけの入力で決まる問い合わせを伴う状態遷移関数, 問い合わせを伴う状態遷移の結果, 問い合わせを伴う状態遷移の関数ポインタ, 問い合わせを伴う状態遷移成功結果,
    読むだけの入力で決まる問い合わせを伴う状態遷移の関数ポインタ,
};
pub use 状態遷移関数::{M状態遷移関数, 状態遷移の関数ポインタ, 状態遷移失敗結果, 状態遷移成功結果};
pub use 設計解釈マーカー::{
    MCommand, MCommandTuple, MEntity, MEntityIdentifier, MModelEvent, MModelState, MNormalizedInput, MOptions, MParameter, MRawInput, MResult, MStateMachineCommandInput, MStateMachineReadOnlyInput, MUninterpretedInput, MValueObject, M不変Data,
    M不変Entity, M共有される不変Data, M可変Entity, M観測結果,
};
