use crate::{MCommand, MModelEvent, MModelState, MParameter, MStateMachineCommandInput, MStateMachineReadOnlyInput, M不変Data, 状態遷移失敗結果, 状態遷移成功結果};
use std::convert::Infallible;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct 検証用の状態;
impl M不変Data for 検証用の状態 {}
impl MModelState for 検証用の状態 {}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum 検証用Event {
    開始した,
    終了した,
}
impl M不変Data for 検証用Event {}
impl MModelEvent for 検証用Event {}

#[derive(Clone)]
pub(super) enum 検証用Command {
    進める,
}
impl M不変Data for 検証用Command {}
impl MStateMachineCommandInput for 検証用Command {}
impl MCommand for 検証用Command {}

#[derive(Clone)]
pub(super) struct 検証用の規則;
impl M不変Data for 検証用の規則 {}
impl MStateMachineReadOnlyInput for 検証用の規則 {}

#[derive(Clone)]
pub(super) struct 検証用の状態遷移Parameter;
impl M不変Data for 検証用の状態遷移Parameter {}
impl MParameter for 検証用の状態遷移Parameter {}

impl 検証用の状態 {
    pub(super) fn try_配列の出来事を返す(
        self,
        _: &検証用Command,
        _: &検証用の規則,
        _: 検証用の状態遷移Parameter,
    ) -> Result<状態遷移成功結果<Self, 検証用Event, [検証用Event; 1]>, 状態遷移失敗結果<Self, Infallible>> {
        Ok(状態遷移成功結果::new(self, [検証用Event::開始した]))
    }
}
