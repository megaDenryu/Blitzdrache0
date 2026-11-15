//! モニターList: OS が答えたモニターの一覧と主のモニター。保存したウインドウの位置がどのモニターの中にあるかを答え、無ければ主のモニターの左上へ移す。

use blitz_design::{MValueObject, M不変Data};
use sengen_egui::{ウインドウの位置と大きさ, 物理画素の位置};
use winit::window::Window;

use super::モニターの範囲def::モニターの範囲;
use super::収める規則def::収める規則;

/// モニターListとは、OS が答えたモニターの範囲の一覧と、主のモニターの範囲(OS が答えなければ無い)の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct モニターList {
    全部: Vec<モニターの範囲>,
    主: Option<モニターの範囲>,
}

impl M不変Data for モニターList {}
impl MValueObject for モニターList {}

impl モニターList {
    /// ウインドウを借りて、OS が答えたモニターを読む。表示倍率を答えられないモニターは含めない。
    pub(super) fn fromウインドウ(ウインドウ: &Window) -> Self {
        Self {
            全部: ウインドウ.available_monitors().filter_map(|モニター| モニターの範囲::fromモニター(&モニター)).collect(),
            主: ウインドウ.primary_monitor().and_then(|モニター| モニターの範囲::fromモニター(&モニター)),
        }
    }

    /// 点が、どれかのモニターの中にあるか。
    pub(super) fn 含むか(&self, 点: 物理画素の位置) -> bool {
        self.全部.iter().any(|モニター| モニター.含むか(点))
    }

    /// 外側の左上を物理画素で読める位置と大きさを、画面の中へ移した値。左上があるモニターに収め、どのモニターの中にも無ければ主のモニターの左上へ移して、主のモニターに収める。主のモニターを OS が答えなければ、元のままにする。
    pub(super) fn calc画面の中へ移した(&self, 位置と大きさ: ウインドウの位置と大きさ, 規則: &収める規則) -> ウインドウの位置と大きさ {
        let Some(左上) = 位置と大きさ.外側の左上の物理画素() else {
            panic!("倍率を添えた位置と大きさは、外側の左上を物理画素で読める");
        };
        if let Some(モニター) = self.全部.iter().find(|モニター| モニター.含むか(左上)) {
            return 規則.calc収めた位置と大きさ(モニター, 位置と大きさ, 左上);
        }
        let Some(主) = self.主 else {
            return 位置と大きさ;
        };
        let Some(主へ移した) = 位置と大きさ.with外側の左上の物理画素(主.左上()) else {
            panic!("倍率を添えた位置と大きさは、外側の左上を物理画素で置き換えられる");
        };
        規則.calc収めた位置と大きさ(&主, 主へ移した, 主.左上())
    }
}
