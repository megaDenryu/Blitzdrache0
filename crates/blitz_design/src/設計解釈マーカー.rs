//! @contract @explain @see 設計解釈マーカーとは、型が設計上どの役割として解釈されるかを、メソッドを持たないトレイトの実装で宣言するマーカーのことである。
//!
//! `Clone` を上位トレイトに置くことでコンパイラが保証するのは複製できることだけである。参照・生ポインタ・内部可変性を持たないことは
//! `cargo xtask conform` の設計オントロジーの検査が `M不変Data` を実装する型に対して見る。固有の `impl` とトレイトの実装に `&mut self`
//! を持たないことは設計の法則として維持するが、機械では検査しない(理由は `_doc/設計/設計オントロジー.md` 2.5.3)。
//! データの役割(`MModelState`・`MStateMachineCommandInput`(下位の `MCommand`・`MCommandTuple` を含む)・`MModelEvent`・`MStateMachineReadOnlyInput`・`MUninterpretedInput`(下位の `MRawInput`・`MNormalizedInput` を含む)・`M観測結果`)はすべて `M不変Data` を上位トレイトに持ち、純粋な所有データであることの宣言を含む。
//! `M不変Data` は、境界を越える転送にも状態の正本にも使われる型である。
//! マーカーは4つの軸を持ち、軸は互いに直交する。ただし、軸をまたぐ排他の組が1つだけある(データの役割の `MCommandTuple` と関数境界の役割の `MParameter`。後に述べる)。データの役割(`MModelState`・`MStateMachineCommandInput`・`MCommand`・`MCommandTuple`・`MModelEvent`・`MStateMachineReadOnlyInput`・`MUninterpretedInput`・`MRawInput`・`MNormalizedInput`・`M観測結果`。因果モデルのどこに現れるか。`M不変Data` はその一種でなく、複数のデータの役割が共有する基底の契約である)、
//! 存在の分類(`MValueObject`・`MEntity`・`MEntityIdentifier`。同一性を持つか)、変更可能性(`M不変Entity`・`M可変Entity`。自己変更を行うか)、
//! 関数境界の役割(`MParameter`・`MOptions`・`MResult`。関数の境界をどう渡るか)である。
//! 「マーカーはメソッドを持たない」の例外は `MEntity` だけである。排他の組は6つある。基底の契約の `M不変Data` と `M共有される不変Data`、変更可能性の `M不変Entity` と `M可変Entity`、関数境界の役割の `MParameter` と `MOptions`、データの役割の `MRawInput` と `MNormalizedInput`、データの役割の `MCommand` と `MCommandTuple`、`MCommandTuple` と関数境界の役割の `MParameter`(軸をまたぐ排他。`MCommand` だけを並べた構造体は `MCommandTuple` を名乗る)である。同じ型が組の両方を名乗ることは `cargo xtask conform` が違反にする。
//! `M共有される不変Data` は `M不変Data` と渡し方で分かれる兄弟の基底の契約であり(複製せず `Arc` で共有して読む)、`M不変Data` と排他である。`M不変Data` を名乗る型が持てる指し先は、このマーカーを名乗る型を指す `Arc` だけである。
//! 参照: `_doc/計画/ユビキタス言語/開発基盤/開発思想/確定した語.md`「MModelStateはM不変Dataである」「存在の分類」、`_doc/設計/設計オントロジー.md` 第2節・2.5節・2.6節。

use std::hash::Hash;

/// @contract @explain @see 設計上の役割: 参照や内部可変性を所有せず、値として複製・受け渡しできる純粋な所有データ。境界を越える転送にも状態の正本にも使われる型である。
/// 意味は次の5つである。内部可変性を持たない。自己変更を行わない(固有の `impl` とトレイトの実装に `&mut self` を持たない)。値として複製・受け渡しできる。
/// 変更が必要な場合は既存の値を書き換えるのではなく新しい値を構築する。変数への再代入や別の値への置き換えそのものは禁止しない。
/// 実装者がこの型を、構築した後に値が変わらない API として使うための書き方の規約(共通の法則・struct の規約・enum の規約)は `_doc/設計/設計オントロジー.md` 2.5.3 にある。
pub trait M不変Data: Clone {}

/// @contract @explain 設計上の役割: 中身が変わらず(内部可変性も自己変更の API も持たない)、渡すときに複製せず1つの実体を共有して読む値。地図や3Dモデルのように大きくてよい。
/// `M不変Data` とは渡し方で分かれる兄弟のマーカーであり、どちらも不変である。`M不変Data` は値を複製して渡し(`Clone` を上位トレイトに持つ)、このマーカーは `Arc` で1つの実体を共有して渡す。
/// Cloneの実装を持たせないため `Clone` を求めない。`M不変Data` と排他である(`cargo xtask conform` が検査する)。`M不変Data` を名乗る型は、このマーカーを名乗る型を `Arc<型>` のフィールドで共有して持てる。
pub trait M共有される不変Data {}

/// @contract @explain 設計上の役割: 純粋な所有データであり、実在し、保持され、状態遷移されるゲームまたはシミュレーションの状態。状態遷移は新しい状態を返す関数が担い、状態自身は `&mut self` を持たない。
pub trait MModelState: M不変Data {}

/// @contract @rejected 設計上の役割: 純粋な所有データであり、状態遷移の役割のコマンドの位置へ入れられる命令(その位置の境界)。下位の `MCommand`(選択肢を数え上げた列挙)と `MCommandTuple`(`MCommand` だけを並べた構造体)の
/// どちらか1つもあわせて名乗る(どちらも名乗らない型と両方を名乗る型は `cargo xtask conform` が違反にする)。状態遷移の役割のコマンドの位置の境界はこのトレイトである。
/// 下位の2つが上位トレイトとしてこれを持ち、型ごとに明示して実装する。2つの全称の実装(`impl<T: MCommand> MStateMachineCommandInput for T` と `MCommandTuple` の同じ形)は、
/// 両方を満たしうる型について実装が重なるとコンパイラが拒むため置けない。
pub trait MStateMachineCommandInput: M不変Data {}

/// @contract 設計上の役割: 純粋な所有データであり、主体が選択・発行する1つの選択(排他的な選択肢のどれか1つ)。必ず選択肢を数え上げた列挙で表す。`MCommandTuple` と排他である。
pub trait MCommand: MStateMachineCommandInput {}

/// @contract @purpose 設計上の役割: 純粋な所有データであり、`MCommand` を名乗る型だけを名前付きのフィールドに並べた構造体(`cargo xtask conform` が検査する)。この形の型は、どれもこのマーカーを名乗る。
/// 独立な選択ごとの `MCommand` を並べて、同じ刻みに届いた命令を1つの値にする。選択の組を1つの列挙の選択肢へ掛け合わせて展開しないためにある。`MCommand` と `MParameter` と排他である。
pub trait MCommandTuple: MStateMachineCommandInput {}

/// @contract @explain 設計上の役割: 純粋な所有データであり、ある状態遷移によって成立した過去の事実。
pub trait MModelEvent: M不変Data {}

/// @contract @explain 設計上の役割: 純粋な所有データであり、状態遷移からは読み取り専用で与えられる規則値(内部可変性を持たず、型自身に可変メソッドを持たない。値の置き換えを型では禁じない)。必ず構造体で表す。
pub trait MStateMachineReadOnlyInput: M不変Data {}

/// @contract @explain 設計上の役割: 純粋な所有データであり、`M解釈関数` がゲームの意味(`MCommand`)へ読み替える前の、ゲームの意味を持たない入力。
/// この型は `MRawInput` か `MNormalizedInput` のどちらか1つもあわせて名乗る(どちらも名乗らない型と両方を名乗る型は `cargo xtask conform` が違反にする)。
pub trait MUninterpretedInput: M不変Data {}

/// @contract @explain 設計上の役割: 純粋な所有データであり、入力の出どころに固有の形のままの、読み替え前の入力(キーの押下・パッドの軸の値など)。値の各成分が特定の種類の装置の部品(キー・軸・ボタン)を名指すならこのマーカーである。`MNormalizedInput` と排他である。
pub trait MRawInput: MUninterpretedInput {}

/// @contract @explain 設計上の役割: 純粋な所有データであり、入力の出どころに依らない形へ整えた、まだゲームの意味を持たない入力。誰が作ったかによらず値の形で決まる。値の各成分が装置に依らない操作(前へ進む・決定する等)を名指すならこのマーカーである。`MRawInput` と排他である。
pub trait MNormalizedInput: MUninterpretedInput {}

/// @contract @explain 設計上の役割: 状態・処理・評価について、その対象の正本や因果を構成せず、外部から観察するために導出された不変データ。法則は6つである。`M観測結果: M不変Data` である。
/// 正本ではない。観測の対象の因果の入力へ戻さない。`MModelEvent`(ドメイン上で成立した過去の事実)ではなく、`M観測結果` は対象を外から見るために導出した情報である。`MResult` の部分型ではない。名前の末尾の結果という語は観測して得た値を指し、関数境界の排他的な帰結(`MResult`)を指さない。`struct` と `enum` の形は固定しない。
/// 現在 `cargo xtask conform` が直接保証するのは `M不変Data` に由来する構文の法則であり、正本の保持と因果への逆流は型と型の関係の解析の対象とする。
pub trait M観測結果: M不変Data {}

/// @contract @explain 関数境界の役割: 関数の実行に必要な必須入力のうち、状態遷移の役割のコマンドの位置へ入れないものを、名前付きのプロパティとして1つの引数オブジェクトへ束ねた型。法則は4つである。関数へ渡す必須入力の組である。
/// 各プロパティは必要だから存在する値である。`Option<T>` をフィールドとして持たない(`cargo xtask conform` が検査する)。不変性は `M不変Data` から継承する。
/// 値が無い状態がドメイン上の必須入力なら、`Option<T>` を置かずにその意味を表す専用の型か列挙へ持ち上げる。意味の決まった値(`MCommand`・`MModelState`・`MStateMachineReadOnlyInput` など)を、関数へ渡す1つの引数へまとめた型も、この役割を名乗る。
/// 状態遷移の役割のコマンドの位置へ入れる命令は `MStateMachineCommandInput` が名乗るため、その下位の `MCommandTuple`(`MCommand` だけを並べた構造体)とこの役割は定義から排他である。
pub trait MParameter: M不変Data {}

/// @contract @explain 関数境界の役割: 関数呼び出し時に、呼び出し側が任意に指定できる設定を束ねる引数オブジェクト。法則は4つである。`Option<T>` をフィールドとして持つことを許す。
/// 全フィールドが `Option<T>` である必要は無い。`Option<T>` を持つこと自体は成立の条件でない。指定してもしなくても関数の呼び出しが成立する設定を束ねる。
pub trait MOptions: M不変Data {}

/// @contract @explain @purpose 関数境界の役割: ある処理・評価の出力の境界で、その処理が取り得る排他的な帰結を表す判別型。標準の `Result<T, E>` と、意味を持つ独自の `enum` が代表形である。
/// 構文の法則は「結果は判別型である」ことであり、`struct` は `MResult` になれない(`cargo xtask conform` が、実装の対象の型が `enum` であることを検査する。標準の `Result` は特例)。
/// 意味の法則は「関数境界の役割であり、単なる状態の列挙ではない」ことであり、`enum 接地状態 { 接地, 空中 }` は判別型だが処理の帰結ではないため `MResult` ではない。独自の `enum` は設計者がこのトレイトを実装したときだけ `MResult` である。
/// 各選択肢が運ぶ値(`状態遷移成功結果`・`状態遷移失敗結果`)そのものは `MResult` ではない。上位トレイトを付けないのは、`Result<T, E>` の性質が `T` と `E` に依存し、一律に `M不変Data` を課せないためである。
pub trait MResult {}

// @contract @purpose 標準の `Result` は型自体の標準の意味(成功と失敗の排他的な帰結)により自動で `MResult` と解釈する。完全に修飾して書くのは、`cargo xtask conform` がこの1行だけを定義をたどらない特例として認識し、同名の独自の型が特例を偽装できないようにするためである。
impl<T, E> MResult for std::result::Result<T, E> {}

/// @contract @purpose 存在の分類: 同一性を持たず、その値そのものによって意味と等価性が決まる型。法則は3つである。自己同一性を持たない。内容が同じなら同じ値として扱う。自己変更せず、変更は新しい値の生成として表す(`M不変Data` から継承する)。
/// 基底を `Eq` でなく `PartialEq` にするのは、`f32` を含む値オブジェクトでは完全な同値(反射律)が成り立たないことがあるためである。`Eq` が成り立つ値オブジェクトと成り立たない値オブジェクトを将来分けてよい。
pub trait MValueObject: M不変Data + PartialEq {}

/// @contract @purpose 存在の分類: ライフサイクルを通して維持される同一性を持ち、状態が変化しても同じものとして追跡される型。同一性は全フィールドの一致ではなく識別子の一致で決まるため、`PartialEq` を要求しない。
/// 設計解釈マーカーの中でこれだけがメソッドを持つ。どの値がそのエンティティの識別子なのかを機械的に取得できるようにするためである。
pub trait MEntity {
    /// @explain このエンティティを同定する識別子の型。値オブジェクトとして扱う。
    type 識別子: MEntityIdentifier;

    fn 識別子(&self) -> &Self::識別子;
}

pub trait MEntityIdentifier: MValueObject + Eq + Hash {}

pub trait M不変Entity: MEntity + M不変Data {}

/// @contract @explain 変更可能性: 同一性を維持したまま内部の状態を更新する設計を意図していることを示す分類のマーカー。`M不変Entity` と排他である。強い追加の法則を持たない。
pub trait M可変Entity: MEntity {}
