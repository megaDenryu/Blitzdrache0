//! ランチャー専用のイベントループ。プロジェクトの保存と表示は層6で持ち、画面は層4へ渡す。
#[path = "ブリッツランチャーdef/ランチャーerrordef.rs"]
mod ランチャーerrordef;
#[path = "ブリッツランチャーdef/ランチャーの操作errordef.rs"]
mod ランチャーの操作errordef;
#[path = "ブリッツランチャーdef/ランチャーへの登録.rs"]
mod ランチャーへの登録;
#[path = "ブリッツランチャーdef/一覧を保存した後の知らせ.rs"]
mod 一覧を保存した後の知らせ;
#[path = "ブリッツランチャーdef/ランチャーの登録行def.rs"]
mod ランチャーの登録行def;
#[path = "ブリッツランチャーdef/ランチャーの登録行listdef.rs"]
mod ランチャーの登録行listdef;
#[path = "ブリッツランチャーdef/ランチャーのプロジェクト管理def.rs"]
mod ランチャーのプロジェクト管理def;
#[path = "ブリッツランチャーdef/ランチャー用の表示を作る.rs"]
mod ランチャー用の表示を作る;
#[path = "ブリッツランチャーdef/ランチャーのウインドウdef.rs"]
mod ランチャーのウインドウdef;
#[path = "ブリッツランチャーdef/ランチャーの受け手def.rs"]
mod ランチャーの受け手def;

pub(crate) use ランチャーerrordef::ランチャーError;
use crate::エディターのウィンドウdef::{エディターの停止Error, 閉じた後の終わり方};
use crate::エディターの起動エラーdef::エディターの起動Error;
use winit::event_loop::{ControlFlow, EventLoop};

pub(crate) fn try_開いて閉じられるまで待つ() -> Result<閉じた後の終わり方, エディターの停止Error> {
    let イベントループ = EventLoop::new().map_err(エディターの起動Error::from)?;
    イベントループ.set_control_flow(ControlFlow::Wait);
    let mut 受け手 = ランチャーの受け手def::ランチャーの受け手::try_new()?;
    イベントループ.run_app(&mut 受け手).map_err(エディターの起動Error::from)?;
    受け手.try_into結果()?;
    Ok(閉じた後の終わり方::閉じられた)
}
