//! @explain @contract @purpose メインのウインドウの位置と大きさ: OSから受けた位置と大きさと、保存した物理画素の値を、同じ作り方で検査して同じ型で扱う。
//! 作る入口は `from外側の左上と中の大きさ` の1つだけであり、保存するときも、保存した値を読み戻すときも、この入口を通す。戻せないウインドウの値(最小化中の位置・幅か高さが0)を保存して次の起動で戻すと、ウインドウが潰れて見えなくなるためである。

use blitz_design::{MValueObject, M不変Data};
use winit::dpi::{PhysicalPosition, PhysicalSize};

/// @external Windows が、最小化中のウインドウの外側の左上の角の位置として答える位置(物理画素)。
const 最小化中のウインドウの外側の左上: PhysicalPosition<i32> = PhysicalPosition::new(-32000, -32000);

/// @explain @contract メインのウインドウの位置と大きさとは、メインのウインドウの外側の左上の角の画面上の位置と、中の大きさの組のうち、ウインドウを戻せる値のことである。どちらも物理画素で測る。中の幅と高さはどちらも0でなく、位置は最小化中のウインドウの位置でない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct メインのウインドウの位置と大きさ {
    外側の左上: PhysicalPosition<i32>,
    中の大きさ: PhysicalSize<u32>,
}

impl M不変Data for メインのウインドウの位置と大きさ {}
impl MValueObject for メインのウインドウの位置と大きさ {}

impl メインのウインドウの位置と大きさ {
    /// @explain @contract 外側の左上の角の位置と、中の大きさから作る。中の幅か高さが0のときと、位置が最小化中のウインドウの位置のときは、戻せないウインドウの値であるため無い。
    pub(crate) fn from外側の左上と中の大きさ(外側の左上: PhysicalPosition<i32>, 中の大きさ: PhysicalSize<u32>) -> Option<Self> {
        let 中の幅か高さが0か = 中の大きさ.width == 0 || 中の大きさ.height == 0;
        let 最小化中の位置か = 外側の左上 == 最小化中のウインドウの外側の左上;
        (!中の幅か高さが0か && !最小化中の位置か).then_some(Self { 外側の左上, 中の大きさ })
    }

    pub(crate) fn 外側の左上(&self) -> PhysicalPosition<i32> {
        self.外側の左上
    }

    pub(crate) fn 中の大きさ(&self) -> PhysicalSize<u32> {
        self.中の大きさ
    }
}
