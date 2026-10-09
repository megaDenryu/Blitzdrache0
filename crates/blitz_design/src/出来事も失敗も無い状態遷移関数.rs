//! 出来事を出さず失敗もしない状態遷移の3つの役割(`Mコマンドで決まる状態遷移関数`・`M読むだけの入力で決まる状態遷移関数`・`M読むだけの入力とParameterで決まる状態遷移関数`)。
//!
//! `M状態遷移関数` の形(規則と状態遷移パラメータを受け、`Result<状態遷移成功結果, 状態遷移失敗結果>` を返す)へ、規則を読まない状態遷移や
//! 出来事を出さない状態遷移を押し込むと、意味を持たない型(読まない規則・受けないパラメータ・起こりえない出来事)を関数の署名と
//! 設計関係グラフへ持ち込み、呼び出し側は起こりえない失敗を毎回ほどくことになる。そこで、次の状態がどの入力だけで決まるかを
//! 役割の名前で言い、関数は次の状態をそのまま返す。どちらも出来事を出さず、失敗しない。
//! 出来事を出す状態遷移・失敗しうる状態遷移は `M状態遷移関数` で宣言する。コマンドを受けずに規則と状態遷移パラメータだけを受け、出来事を出さず失敗しない状態遷移は
//! `M読むだけの入力とParameterで決まる状態遷移関数` で宣言する(例は目的地への到達の判定であり、道順が規則、プレイヤーの位置が状態遷移パラメータである)。
//! 参照: `_doc/設計/設計オントロジー.md` 第3節。

use crate::設計解釈マーカー::{MModelState, MParameter, MStateMachineCommandInput, MStateMachineReadOnlyInput};

/// 次の状態が、今の状態と状態遷移が受け取る命令(`MCommand` か `MCommandTuple`)だけで決まる状態遷移。規則を読まず、出来事を出さず、失敗しない。状態は値で受け取り、コマンドは参照で読む。
/// コマンドの位置は `MCommand` も `MCommandTuple` も受け取る(境界は両者の上位の `MStateMachineCommandInput`)。
#[derive(Clone, Copy)]
pub struct Mコマンドで決まる状態遷移関数<状態: MModelState, コマンド: MStateMachineCommandInput>(fn(状態, &コマンド) -> 状態);

impl<状態: MModelState, コマンド: MStateMachineCommandInput> Mコマンドで決まる状態遷移関数<状態, コマンド> {
    /// 関数をコマンドで決まる状態遷移の役割で包む。
    pub const fn 生成する(関数: fn(状態, &コマンド) -> 状態) -> Self {
        Self(関数)
    }

    /// 包んだ関数へ状態とコマンドを渡し、次の状態を得る。
    pub fn 呼び出す(&self, 状態: 状態, コマンド: &コマンド) -> 状態 {
        (self.0)(状態, コマンド)
    }
}

/// 次の状態が、今の状態と規則だけで決まる状態遷移。コマンドを受けず、出来事を出さず、失敗しない。状態は値で受け取り、規則は参照で読む。
#[derive(Clone, Copy)]
pub struct M読むだけの入力で決まる状態遷移関数<状態: MModelState, 規則: MStateMachineReadOnlyInput>(fn(状態, &規則) -> 状態);

impl<状態: MModelState, 規則: MStateMachineReadOnlyInput> M読むだけの入力で決まる状態遷移関数<状態, 規則> {
    /// 関数を読むだけの入力で決まる状態遷移の役割で包む。
    pub const fn 生成する(関数: fn(状態, &規則) -> 状態) -> Self {
        Self(関数)
    }

    /// 包んだ関数へ状態と規則を渡し、次の状態を得る。
    pub fn 呼び出す(&self, 状態: 状態, 規則: &規則) -> 状態 {
        (self.0)(状態, 規則)
    }
}

/// 次の状態が、今の状態と規則と状態遷移パラメータだけで決まる状態遷移。コマンドを受けず、出来事を出さず、失敗しない。状態と状態遷移パラメータは値で受け取り、規則は参照で読む。
#[derive(Clone, Copy)]
pub struct M読むだけの入力とParameterで決まる状態遷移関数<状態: MModelState, 規則: MStateMachineReadOnlyInput, パラメータ: MParameter>(fn(状態, &規則, パラメータ) -> 状態);

impl<状態: MModelState, 規則: MStateMachineReadOnlyInput, パラメータ: MParameter> M読むだけの入力とParameterで決まる状態遷移関数<状態, 規則, パラメータ> {
    /// 関数を読むだけの入力とParameterで決まる状態遷移の役割で包む。
    pub const fn 生成する(関数: fn(状態, &規則, パラメータ) -> 状態) -> Self {
        Self(関数)
    }

    /// 包んだ関数へ状態と規則と状態遷移パラメータを渡し、次の状態を得る。
    pub fn 呼び出す(&self, 状態: 状態, 規則: &規則, パラメータ: パラメータ) -> 状態 {
        (self.0)(状態, 規則, パラメータ)
    }
}
