// ランチャーの生成条件から、テーマと日本語フォントを備えたUI専用の表示を作る工程。UIだけを描くレンダラーの生成条件は共有の層が作り、ここはウインドウの題名とアイコンとテーマとフォントだけを決める。
use super::ランチャーerrordef::ランチャーError;
use blitz_appearance::見え方の方式の組;
use blitz_display::アプリのウインドウdef::{アプリのウインドウ, 表示の生成条件};
use winit::{event_loop::ActiveEventLoop, window::Window};

pub(super) fn try_表示を作る(イベントループ: &ActiveEventLoop) -> Result<アプリのウインドウ, ランチャーError> {
    let 属性 = Window::default_attributes().with_title("ブリッツランチャー");
    #[cfg(windows)]
    let 属性 = crate::アプリのアイコンdef::アプリのアイコン::from実行ファイル().ウィンドウの属性へ付ける(属性);
    let 条件 = 表示の生成条件::from_uiだけを描くレンダラーの生成条件(見え方の方式の組::uiだけを描くレンダラーの生成条件を作る());
    let 表示 = アプリのウインドウ::try_new(イベントループ, 属性, 条件)?;
    blitz_editor_view::画面のテーマ.適用する(表示.eguiの本体());
    if let Err(理由) = sengen_egui::日本語フォントの候補::標準で入っている候補().最初に読めたものを設定する(表示.eguiの本体()) {
        log::error!("[blitz_launcher] {理由}。表示が崩れる場合はOSへ日本語フォントを導入する");
    }
    Ok(表示)
}
