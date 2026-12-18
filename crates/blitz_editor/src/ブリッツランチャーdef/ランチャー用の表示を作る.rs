// @explain @coupled テーマと日本語フォントを備えたUI専用の表示を作る工程。UIだけを描くアプリのウインドウは共有の層が作り、ここはウインドウの題名とアイコンとテーマとフォントだけを決める。
use super::ランチャーerror::ランチャーError;
use blitz_display::アプリのウインドウdef::UIだけを描くアプリのウインドウ;
use winit::{event_loop::ActiveEventLoop, window::Window};

pub(super) fn try_表示を作る(イベントループ: &ActiveEventLoop) -> Result<UIだけを描くアプリのウインドウ, ランチャーError> {
    let 属性 = Window::default_attributes().with_title("ブリッツランチャー");
    #[cfg(windows)]
    let 属性 = crate::アプリのアイコンdef::アプリのアイコン::from実行ファイル().ウインドウの属性へ付ける(属性);
    let 表示 = UIだけを描くアプリのウインドウ::try_fromイベントループとウインドウの属性(イベントループ, 属性)?;
    blitz_editor_view::標準のテーマ.適用する(表示.eguiの本体());
    if let Err(理由) = sengen_egui::日本語フォントの候補::標準で入っている候補().最初に読めたものを設定する(表示.eguiの本体()) {
        log::error!("[blitz_launcher] {理由}。表示が崩れる場合はOSへ日本語フォントを導入する");
    }
    Ok(表示)
}
