//! モニターに対するウインドウの位置: OS が答えたモニターの並びを基準に、保存したウインドウの位置が今のどれかのモニターの中にあるかを判定し、無ければ主のモニターの左上へ移す。
//! 保存したウインドウの位置と大きさを戻すときに、メインのウインドウとメインでないウインドウが同じ判定と同じ移し先を使うため、1つの型にまとめる。メインのウインドウは、モニターと表示倍率を答えるために借りる。

use blitz_editor_view::エディターのパネルの並べ方;
use sengen_egui::{ウインドウの位置と大きさ, 並べ方の操作, 画素の組};
use winit::dpi::PhysicalPosition;
use winit::window::Window;

use crate::エディターの利用者ごとの設定def::メインのウインドウの位置と大きさ;

pub(super) struct モニターに対するウインドウの位置<'a> {
    ウインドウ: &'a Window,
}

impl<'a> モニターに対するウインドウの位置<'a> {
    pub(super) fn new(ウインドウ: &'a Window) -> Self {
        Self { ウインドウ }
    }

    /// 保存したメインのウインドウの位置と大きさを、ウインドウへ戻す。位置は、どれかのモニターの中にあるときだけ戻し、無ければ主のモニターの左上へ移す。
    pub(super) fn メインのウインドウへ戻す(&self, 保存した: メインのウインドウの位置と大きさ) {
        let _ = self.ウインドウ.request_inner_size(保存した.中の大きさ());
        let 左上 = 保存した.外側の左上();
        if self.左上がどれかのモニターの中か(左上) {
            self.ウインドウ.set_outer_position(左上);
        } else if let Some(主) = self.ウインドウ.primary_monitor() {
            self.ウインドウ.set_outer_position(主.position());
        }
    }

    /// 並べ方が持つメインでないウインドウのうち、左上がどのモニターの中にも無いものを、主のモニターの左上へ移した並べ方。
    pub(super) fn calc画面の中へ移したメインでないウインドウの並べ方(&self, 並べ方: &エディターのパネルの並べ方) -> エディターのパネルの並べ方 {
        let mut 移した並べ方 = 並べ方.clone();
        let (Some(主), 倍率) = (self.ウインドウ.primary_monitor(), self.ウインドウ.scale_factor()) else {
            return 移した並べ方;
        };
        let 主の左上 = 主.position().to_logical::<f32>(倍率);
        for (番号, 位置と大きさ) in 並べ方.メインでないウインドウの並び() {
            let 左上 = 位置と大きさ.外側の左上().eguiの位置へ渡す値();
            let 物理の左上 = winit::dpi::LogicalPosition::new(左上.x, 左上.y).to_physical::<i32>(倍率);
            if !self.左上がどれかのモニターの中か(物理の左上) {
                let 移した = ウインドウの位置と大きさ::new(画素の組(主の左上.x, 主の左上.y), 位置と大きさ.中の大きさ());
                移した並べ方 = 移した並べ方
                    .try_apply並べ方の操作(並べ方の操作::ウインドウの位置と大きさを変える(番号, 移した))
                    .unwrap_or_else(|エラー| panic!("同じ並べ方から取ったメインでないウインドウの位置と大きさを変えられなかった: {エラー}"));
            }
        }
        移した並べ方
    }

    // 物理画素で測った左上の点が、OS が答えたどれかのモニターの中にあるか。
    fn 左上がどれかのモニターの中か(&self, 左上: PhysicalPosition<i32>) -> bool {
        self.ウインドウ.available_monitors().any(|モニター| {
            let (位置, 大きさ) = (モニター.position(), モニター.size());
            let 右 = i64::from(位置.x) + i64::from(大きさ.width);
            let 下 = i64::from(位置.y) + i64::from(大きさ.height);
            (i64::from(位置.x)..右).contains(&i64::from(左上.x)) && (i64::from(位置.y)..下).contains(&i64::from(左上.y))
        })
    }
}
