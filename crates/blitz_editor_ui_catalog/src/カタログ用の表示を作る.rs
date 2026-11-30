//! テーマと日本語フォントを備えたUI専用の表示を作る工程。UIだけを描くアプリのウインドウは共有の層が作り、ここはウインドウの題名と、求める内側の大きさと、最初のデザインのテーマと、日本語のフォントだけを決める。
//! 日本語フォントが見つからなくても、表示は続ける(文字が崩れる)。失敗の理由は標準エラー出力へ出す。ログの受け手は、プロセス全体で1つであり、登録してよいのはエディターのコンポジションルートだけである。

use blitz_display::アプリのウインドウdef::UIだけを描くアプリのウインドウ;
use blitz_editor_view::画面のデザイン;
use winit::{event_loop::ActiveEventLoop, window::Window};

use crate::ウインドウの求める大きさdef::ウインドウの求める大きさ;
use crate::カタログerrordef::カタログError;

pub(crate) fn try_表示を作る(
    イベントループ: &ActiveEventLoop, 最初のデザイン: 画面のデザイン, 求める大きさ: ウインドウの求める大きさ
) -> Result<UIだけを描くアプリのウインドウ, カタログError> {
    let 属性 = 求める大きさ.with属性へ足す(Window::default_attributes().with_title("UIのカタログ"));
    let 表示 = UIだけを描くアプリのウインドウ::try_fromイベントループとウィンドウの属性(イベントループ, 属性)?;
    最初のデザイン.toテーマ().適用する(表示.eguiの本体());
    if let Err(理由) = sengen_egui::日本語フォントの候補::標準で入っている候補().最初に読めたものを設定する(表示.eguiの本体()) {
        eprintln!("[ui-catalog] {理由}。表示が崩れる場合は OS へ日本語フォントを導入する");
    }
    Ok(表示)
}
