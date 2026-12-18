//! @explain @purpose テーマを備えたUI専用の表示を作る工程。UIだけを描くアプリのウインドウは共有の層が作り、ここはウインドウの題名と、求める内側の大きさと、最初のデザインのテーマだけを決める。
//! 日本語フォントは、ウインドウを作った後に受け手の描き方が設定する。読めないときに表示を続けるか失敗にするかは、人が見る起動か書き出しかで違うためである。

use blitz_display::アプリのウインドウdef::UIだけを描くアプリのウインドウ;
use blitz_editor_view::画面のデザイン;
use winit::{event_loop::ActiveEventLoop, window::Window};

use crate::ウインドウに求める大きさdef::ウインドウに求める大きさ;
use crate::カタログerror::カタログError;

pub(crate) fn try_表示を作る(
    イベントループ: &ActiveEventLoop, 最初のデザイン: 画面のデザイン, 求める大きさ: ウインドウに求める大きさ
) -> Result<UIだけを描くアプリのウインドウ, カタログError> {
    let 属性 = 求める大きさ.属性へ大きさを設定する(Window::default_attributes().with_title("UIのカタログ"));
    let 表示 = UIだけを描くアプリのウインドウ::try_fromイベントループとウインドウの属性(イベントループ, 属性)?;
    最初のデザイン.toテーマ().適用する(表示.eguiの本体());
    Ok(表示)
}
