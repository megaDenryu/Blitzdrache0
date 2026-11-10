// 書き捨ての足場(候補132 段階2 の S3)。結果を設計の文書へ写したら消す。
// winit のイベントループでウインドウを1つ作り、UIだけを描くアプリのウインドウを作って、小さな UI を数フレーム描いて提示し、捨てて終える。
// 成否は終了コードで返し、標準出力に提示したフレーム数を1行書く。検証層の誤りは、レンダラーが標準エラー出力へ `[検証層]` の行で出す。

use std::process::ExitCode;

use blitz_display::アプリのウインドウdef::{UIだけを描くアプリのウインドウ, UIへ描く画面, アプリのウインドウError, 再描画の要求, 画面の応答};
use blitz_render::{UIだけの描画の結果, レンダラーError};
use thiserror::Error;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

const 提示する目標のフレーム数: u32 = 5;
const 描画を試す上限の回数: u32 = 200;

#[derive(Debug, Error)]
enum 足場Error {
    #[error("UIだけを描くアプリのウインドウを作れなかった: {0}")]
    ウインドウの生成(#[from] アプリのウインドウError),
    #[error("UIだけを描いて提示できなかった: {0}")]
    提示(#[from] レンダラーError),
    #[error("イベントループが失敗した: {0}")]
    イベントループ(#[from] winit::error::EventLoopError),
    #[error("{試した数}回の描画で{提示した数}フレームしか提示できなかった(目標は{目標}フレーム)")]
    提示が足りない { 試した数: u32, 提示した数: u32, 目標: u32 },
}

// 数フレーム分の小さな画面。操作を返さず、再描画も求めない。
struct 小さな画面;

impl UIへ描く画面 for 小さな画面 {
    type 操作 = ();

    fn render_ui(&mut self, コンテキスト: &egui::Context) -> 画面の応答<()> {
        let _ = egui::CentralPanel::default().show(コンテキスト, |ui| {
            let _ = ui.label("UIだけを描くアプリのウインドウの足場");
        });
        画面の応答::new(Vec::new(), 再描画の要求::要求なし)
    }
}

struct 足場の報告 {
    提示した数: u32,
    失敗: Option<足場Error>,
}

struct 足場の受け手 {
    表示: Option<UIだけを描くアプリのウインドウ>,
    試した数: u32,
    提示した数: u32,
    失敗: Option<足場Error>,
}

impl 足場の受け手 {
    fn new() -> Self {
        Self {
            表示: None,
            試した数: 0,
            提示した数: 0,
            失敗: None,
        }
    }

    // 表示を捨ててイベントループを終える。レンダラーはここで破棄される。
    fn 終える(&mut self, イベントループ: &ActiveEventLoop) {
        self.表示 = None;
        イベントループ.exit();
    }

    fn 失敗して終える(&mut self, イベントループ: &ActiveEventLoop, 理由: 足場Error) {
        self.失敗 = Some(理由);
        self.終える(イベントループ);
    }

    // 1回描いて提示し、結果を数えて、続けるか終えるかを決める。
    fn 一回描く(&mut self, イベントループ: &ActiveEventLoop) {
        let Some(表示) = self.表示.as_mut() else { return };
        let 結果 = try_描いて提示する(表示);
        self.試した数 += 1;
        match 結果 {
            Ok(UIだけの描画の結果::提示した(_)) => self.提示した数 += 1,
            Ok(UIだけの描画の結果::見送った(_)) => {}
            Err(理由) => {
                self.失敗して終える(イベントループ, 理由);
                return;
            }
        }
        self.続きを決める(イベントループ);
    }

    fn 続きを決める(&mut self, イベントループ: &ActiveEventLoop) {
        if self.提示した数 >= 提示する目標のフレーム数 {
            self.終える(イベントループ);
        } else if self.試した数 >= 描画を試す上限の回数 {
            let 理由 = 足場Error::提示が足りない {
                試した数: self.試した数,
                提示した数: self.提示した数,
                目標: 提示する目標のフレーム数,
            };
            self.失敗して終える(イベントループ, 理由);
        } else if let Some(表示) = self.表示.as_ref() {
            表示.メインのウインドウ().request_redraw();
        }
    }

    // イベントループが終わった後の報告にする。失敗が記録されておらず目標にも届かなかったときは、ウインドウが先に閉じられたとして失敗にする。
    fn into報告(self) -> 足場の報告 {
        let 失敗 = match self.失敗 {
            Some(理由) => Some(理由),
            None if self.提示した数 < 提示する目標のフレーム数 => Some(足場Error::提示が足りない {
                試した数: self.試した数,
                提示した数: self.提示した数,
                目標: 提示する目標のフレーム数,
            }),
            None => None,
        };
        足場の報告 {
            提示した数: self.提示した数,
            失敗,
        }
    }
}

fn try_描いて提示する(表示: &mut UIだけを描くアプリのウインドウ) -> Result<UIだけの描画の結果, 足場Error> {
    let 成果 = 表示.try_ui描画データを作る(&mut 小さな画面).map_err(|理由| 理由.into応答と原因().1)?;
    let (_応答, 描画データ) = 成果.into応答と描画データ();
    Ok(表示.レンダラーmut().try_uiだけを描いて提示する(&描画データ, &[])?)
}

impl ApplicationHandler for 足場の受け手 {
    fn resumed(&mut self, イベントループ: &ActiveEventLoop) {
        if self.表示.is_some() {
            return;
        }
        let 属性 = Window::default_attributes().with_title("UIだけを描くアプリのウインドウの足場");
        match UIだけを描くアプリのウインドウ::try_fromイベントループとウィンドウの属性(イベントループ, 属性) {
            Ok(表示) => {
                表示.メインのウインドウ().request_redraw();
                self.表示 = Some(表示);
            }
            Err(理由) => self.失敗して終える(イベントループ, 理由.into()),
        }
    }

    fn window_event(&mut self, イベントループ: &ActiveEventLoop, _識別子: WindowId, 出来事: WindowEvent) {
        match 出来事 {
            WindowEvent::CloseRequested => self.終える(イベントループ),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                if let Some(表示) = self.表示.as_mut() {
                    表示.提示寸法の変更を通知する();
                }
            }
            WindowEvent::RedrawRequested => self.一回描く(イベントループ),
            _ => {}
        }
    }
}

fn 足場を走らせる() -> 足場の報告 {
    let mut 受け手 = 足場の受け手::new();
    let 実行の結果 = EventLoop::new().and_then(|イベントループ| イベントループ.run_app(&mut 受け手));
    if let Err(理由) = 実行の結果 {
        受け手.失敗 = Some(理由.into());
    }
    受け手.into報告()
}

fn main() -> ExitCode {
    let 報告 = 足場を走らせる();
    println!("提示したフレーム数: {}", 報告.提示した数);
    match 報告.失敗 {
        None => ExitCode::SUCCESS,
        Some(理由) => {
            eprintln!("UIだけを描くアプリのウインドウの足場が失敗した: {理由}");
            ExitCode::FAILURE
        }
    }
}
