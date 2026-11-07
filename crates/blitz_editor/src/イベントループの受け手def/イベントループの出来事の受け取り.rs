//! イベントループの出来事の受け取り: winit の `ApplicationHandler` の実装。ウィンドウの出来事を、文書の置き場を貸す組と一緒にウィンドウの状態へ、利用者の出来事(届いた Web の要求と、画面なしの起動の終わりの知らせ)を、文書の置き場と一緒に Web配信へ配る。
//! トレイトの実装を型の固有のメソッドと分けて置く(`.claude/規約/コード/分割.md`「切り出しの根拠義務」の1)。
//! メインのウインドウの閉じる要求とメニューの終了は、Web の編集ファイルの未保存の問いを先に通してから、ネイティブのファイルを閉じる手順へ進む(`閉じる前の置き場の問い`)。
//! エディターが開いた直後に、開く前に起きた失敗(保存した設定を読めなかったこと・ゲートウェイを起動できなかったこと)をお知らせの帯へ出す。

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

use super::イベントループの受け手;
use crate::エディターの利用者の出来事def::エディターの利用者の出来事;
use crate::書き換えのために借りた文書の置き場def::書き換えのために借りた文書の置き場;

impl ApplicationHandler<エディターの利用者の出来事> for イベントループの受け手 {
    fn resumed(&mut self, イベントループ: &ActiveEventLoop) {
        if let (Some(ウィンドウ), Some(選び方)) = (&mut self.ウィンドウ, &self.選び方) {
            ウィンドウ.on再開(イベントループ, 選び方);
        }
        self.出していない失敗を出す();
    }

    // 描画の要求では、描画が Web の画面のパネルへ表示を渡し、描画の後にパネルが求めた操作を行う。描画以外の出来事は、パネルの表示も求めも変えないため、何もしない。
    fn window_event(&mut self, イベントループ: &ActiveEventLoop, ウィンドウの識別子: WindowId, ウィンドウの出来事: WindowEvent) {
        let 描画の要求か = matches!(ウィンドウの出来事, WindowEvent::RedrawRequested);
        // メインのウインドウの閉じる要求は、Web の編集ファイルの未保存の問いを通ってから、ネイティブのファイルを閉じる手順へ配る。
        // 文書の置き場は、この出来事のあいだだけエディターへ貸す。描画には、Web配信が組んだ Web の画面のパネルの表示も渡す。
        let mut web配信の操作list = Vec::new();
        if self.ウィンドウの出来事を配ってよいか(ウィンドウの識別子, &ウィンドウの出来事)
            && let Some(ウィンドウ) = &mut self.ウィンドウ
        {
            let mut 文書の置き場 = 書き換えのために借りた文書の置き場::from置き場とweb配信(&mut self.文書の置き場, &self.web配信);
            web配信の操作list = ウィンドウ.onウィンドウの出来事(イベントループ, ウィンドウの識別子, ウィンドウの出来事, &mut 文書の置き場, self.web配信.画面の表示());
        }
        if 描画の要求か {
            self.web画面の求めを行う(web配信の操作list);
        }
    }

    // メニューの終了は、眠る前に、閉じる要求と同じ順(Web の問い、ネイティブのファイルを閉じる手順、終わり)で進める。眠る前に、問いの間に溜まった閉じる要求の読み捨てを終える(`閉じる要求の受け付け`)。
    fn about_to_wait(&mut self, イベントループ: &ActiveEventLoop) {
        self.閉じる要求.on待機に入る();
        self.メニューの終了を進める(イベントループ);
        self.再生を始める求めがあれば手順を順に行う(イベントループ);
        if let Some(ウィンドウ) = &mut self.ウィンドウ {
            ウィンドウ.on待機に入る前(イベントループ);
        }
    }

    fn user_event(&mut self, イベントループ: &ActiveEventLoop, 出来事: エディターの利用者の出来事) {
        match 出来事 {
            エディターの利用者の出来事::要求が届いた(届いた) => {
                self.出していない失敗.extend(self.web配信.受けて返す(届いた, &mut self.文書の置き場));
                self.エディターの題名を揃える();
                self.出していない失敗を出す();
            }
            // 保存していない変更は捨てる。保存は明示の操作である。
            エディターの利用者の出来事::終える => {
                self.web配信.止める();
                イベントループ.exit();
            }
        }
    }
}
