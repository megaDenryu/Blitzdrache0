//! レンダラーが所有する、ウィンドウのハンドルの元。raw-window-handleの契約が保証するのは、生のハンドルが取り出した`&self`の借用のあいだ有効であることだけである。
//! レンダラーはwgpuと同じ考え方に立ち、ハンドルを返せる値そのものを所有し続けることでネイティブのウィンドウの寿命を保ち、ウィンドウに結び付く描画面を破棄した後にだけその値を手放す。
//! この考え方は、値が生きているあいだネイティブのウィンドウも生きている環境でだけ成り立つ。今想定するのはWindowsの`winit::window::Window`だけであり、値より先にネイティブのウィンドウが消える環境(Androidなど)はこの前提の外である。
//! トレイトをunsafeにしないのは、実装する側のblitz_appが`forbid(unsafe_code)`であり、unsafeな実装を書けないためである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断16」。

use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

/// 表示ハンドルとウィンドウハンドルを返せて、スレッドをまたいで渡せる値。ゲームでは`winit::window::Window`が実装し、ゲームは`Arc<Window>`を`Arc<dyn ウィンドウのハンドルの元>`へ変えて渡す。
pub trait ウィンドウのハンドルの元: HasWindowHandle + HasDisplayHandle + Send + Sync {}

impl<元: HasWindowHandle + HasDisplayHandle + Send + Sync + ?Sized> ウィンドウのハンドルの元 for 元 {}
