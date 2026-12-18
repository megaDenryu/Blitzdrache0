//! @purpose @external 読み上げ対応の求め: 起動の引数が、読み上げ対応(AccessKit で OS の UI Automation へ部品の名前と矩形を出すこと)を使うことを求めているかの区別。
//! 求めはイベントループを知らない値であり、起動の引数の読み取りが作る。イベントループができた後に、出来事の送り手と組にして `読み上げ対応の指定` へ変える。
//! 読み上げ対応は、既定では使わない。Windows には、読み上げの道具でなくても UI Automation へ問い合わせる常駐の道具があり、使う指定にすると、その問い合わせのたびに egui が毎フレーム木を作る費用が掛かるためである。

use blitz_design::{MValueObject, M不変Data};
use winit::event_loop::EventLoopProxy;

use crate::エディターのイベントループへ送る出来事def::エディターのイベントループへ送る出来事;
use crate::読み上げ対応の指定def::読み上げ対応の指定;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 読み上げ対応の求め {
    /// @explain 引数が求めていない。ウインドウは見える状態で作り、AccessKit をつながない。
    求めない,
    /// @explain 引数が求めている。ウインドウを見えない状態で作って AccessKit をつなぎ、その後に見せる。
    求める,
}

impl M不変Data for 読み上げ対応の求め {}
impl MValueObject for 読み上げ対応の求め {}

impl 読み上げ対応の求め {
    /// @explain 求めているなら、AccessKit の出来事をイベントループへ送る送り手を持つ指定にする。求めていないなら、送り手は使わずに捨てる。
    pub(crate) fn to読み上げ対応の指定(self, 出来事の送り手: EventLoopProxy<エディターのイベントループへ送る出来事>) -> 読み上げ対応の指定 {
        match self {
            Self::求めない => 読み上げ対応の指定::使わない,
            Self::求める => 読み上げ対応の指定::使う(出来事の送り手),
        }
    }
}
