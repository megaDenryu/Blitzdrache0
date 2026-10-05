//! レンダラーが所有する、ウインドウのハンドルの元。生のハンドルは指す先の寿命を持たないため、レンダラーはハンドルを返す値そのものを
//! 所有し、ウインドウに結び付く描画面を破棄した後にだけ手放す。これで、ハンドルの指すウインドウが描画面より先に消えないことを型が守る。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断16」。

use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

/// 表示ハンドルとウインドウハンドルを返せて、スレッドをまたいで渡せる値。ゲームでは`Arc<winit::window::Window>`が実装する。
pub trait ウインドウのハンドルの元: HasWindowHandle + HasDisplayHandle + Send + Sync {}

impl<元: HasWindowHandle + HasDisplayHandle + Send + Sync + ?Sized> ウインドウのハンドルの元 for 元 {}
