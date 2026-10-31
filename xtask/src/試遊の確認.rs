//! `playtest-check` コマンド: `playtest-build` を走らせた後、置き場のエディターに、ゲームのDLLの読み込みを通しで走らせ、終わり方を判定する自動テストである。
//!
//! 判定することは2つである。1つは、置き場のエディターを PATH を足さずに `--playtest-load-check` で起こし、終了コードが0(ゲームのDLLを照らし合わせて読み込み、再生の選択肢ごとに世界実行を作って捨て、DLLを外せた)であること。
//! もう1つは、置き場の写しのゲームのDLLの末尾に1バイト足し(記録は変えず)、写しのエディターを同じ引数で起こして、終了コードが2(記録との照らし合わせで断った)であること。
//! 成功の行は `[xtask] playtest-check成功`、失敗の行は `[xtask] playtest-check失敗: <理由>` である(検証員がログの末尾で照らす)。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の1節の2、`_doc/設計/試遊のDLLの実装の設計/命令/U2b.md`。

#[path = "試遊の確認/エディターの終了def.rs"]
mod エディターの終了def;
#[path = "試遊の確認/エディターの読み込みの確認def.rs"]
mod エディターの読み込みの確認def;
#[path = "試遊の確認/試遊の確認errordef.rs"]
mod 試遊の確認errordef;
#[path = "試遊の確認/置き場の写しdef.rs"]
mod 置き場の写しdef;

use std::process::ExitCode;

use crate::試遊のビルド::試遊のビルドの工程;
use エディターの終了def::エディターの終了;
use エディターの読み込みの確認def::エディターの読み込みの確認;
use 試遊の確認errordef::試遊の確認Error;
use 置き場の写しdef::置き場の写し;

/// `playtest-check` の入口。成功の行と失敗の行は、検証員がログの末尾で照らす形に固定する。
pub(crate) fn 試遊の確認を走らせる() -> ExitCode {
    match try_読み込みの自動テストを走らせる() {
        Ok(()) => {
            println!("[xtask] playtest-check成功");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] playtest-check失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

fn try_読み込みの自動テストを走らせる() -> Result<(), 試遊の確認Error> {
    let 置き場 = 試遊のビルドの工程::try_new()?.try_組んで置き場へ並べる()?;
    エディターの読み込みの確認::new(置き場.エディターの実行ファイル()).check終了が期待どおり("置き場のエディター", エディターの終了::成功)?;
    println!("[xtask] 置き場のエディターが、ゲームのDLLを照らし合わせて読み込み、外せた");
    let 写し = 置き場の写し::try_作る(置き場.ディレクトリ())?;
    let 結果 = 写し.try_壊したゲームのDLLの断りを判定する(置き場.エディターの実行ファイル());
    写し.消す();
    結果?;
    println!("[xtask] 記録と合わないゲームのDLLを、エディターが読み込まずに断った");
    Ok(())
}
