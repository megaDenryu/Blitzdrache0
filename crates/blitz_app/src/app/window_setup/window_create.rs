//! @explain アプリ用ウインドウのタイトルと固定初期寸法を、ウインドウの属性にする。ウインドウの生成はアプリのウインドウが行う。

use winit::dpi::PhysicalSize;
use winit::window::WindowAttributes;

const 初期幅: u32 = 1280;
const 初期高さ: u32 = 720;

pub(super) fn ウインドウの属性を作る() -> WindowAttributes {
    WindowAttributes::default().with_title("Blitzdrache0").with_inner_size(PhysicalSize::new(初期幅, 初期高さ))
}
