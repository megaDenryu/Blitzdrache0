//! 足場テスト: PEの読み取りが、手で組んだ最小のPEのバイト列と、実際に動いているxtaskの実行ファイルを意図どおりに読むかを確かめる。マージの前に消す。

use blitz_file::絶対ファイルパス;

use super::super::peの表のparseerrordef::PEの表のparseError;
use super::PEの表;
use super::peの表足場test準備::{値を書く16, 値を書く32, 最小のpe};

fn 名前の文字列(名前の並び: &[super::super::DLLの名前]) -> Vec<String> {
    名前の並び.iter().map(ToString::to_string).collect()
}

#[test]
fn 公開表の名前の数と零でない公開のアドレスの数を読む() {
    let 表 = PEの表::try_parseバイト列(&最小のpe()).unwrap();
    let 公開表 = 表.公開表().unwrap();
    assert_eq!((公開表.名前の数(), 公開表.公開のアドレスの数()), (2, 2));
}

#[test]
fn 通常の取り込みと遅延の取り込みを別々に並び順のまま読む() {
    let 表 = PEの表::try_parseバイト列(&最小のpe()).unwrap();
    assert_eq!(名前の文字列(表.取り込みの表().通常の取り込み()), ["KERNEL32.dll", "std-abc.dll"]);
    assert_eq!(名前の文字列(表.取り込みの表().遅延の取り込み()), ["Blitz_Engine_Shared.dll"]);
}

#[test]
fn 公開表も取り込みの表も無いpeは公開表が無く取り込みが空になる() {
    let mut バイト列 = 最小のpe();
    値を書く32(&mut バイト列, 0x108, 0);
    値を書く32(&mut バイト列, 0x108 + 8, 0);
    値を書く32(&mut バイト列, 0x108 + 13 * 8, 0);
    let 表 = PEの表::try_parseバイト列(&バイト列).unwrap();
    assert!(表.公開表().is_none());
    assert!(表.取り込みの表().通常の取り込み().is_empty() && 表.取り込みの表().遅延の取り込み().is_empty());
}

#[test]
fn 取り込みの表が途中で切れていれば範囲の外のエラーになる() {
    let mut バイト列 = 最小のpe();
    バイト列.truncate(0x310);
    assert!(matches!(PEの表::try_parseバイト列(&バイト列), Err(PEの表のparseError::範囲の外 { .. })));
}

#[test]
fn 公開のアドレスの表が範囲の外へ伸びていれば範囲の外のエラーになる() {
    let mut バイト列 = 最小のpe();
    値を書く32(&mut バイト列, 0x200 + 20, 0x4000_0000);
    assert!(matches!(PEの表::try_parseバイト列(&バイト列), Err(PEの表のparseError::範囲の外 { .. })));
}

#[test]
fn 区画の外を指す名前の位置はエラーになる() {
    let mut バイト列 = 最小のpe();
    値を書く32(&mut バイト列, 0x300 + 12, 0x9000);
    assert!(matches!(PEの表::try_parseバイト列(&バイト列), Err(PEの表のparseError::区画に無いアドレス { .. })));
}

#[test]
fn ビット幅32の形は対応しない形のエラーになる() {
    let mut バイト列 = 最小のpe();
    値を書く16(&mut バイト列, 0x98, 0x10B);
    assert!(matches!(PEの表::try_parseバイト列(&バイト列), Err(PEの表のparseError::対応しない形 { 魔法の数: 0x10B })));
}

#[test]
fn 属性の最下位のビットが立っていない遅延の取り込みは対応しない形のエラーになる() {
    let mut バイト列 = 最小のpe();
    値を書く32(&mut バイト列, 0x380, 0);
    値を書く32(&mut バイト列, 0x380 + 4, 0x3C0);
    assert!(matches!(PEの表::try_parseバイト列(&バイト列), Err(PEの表のparseError::対応しない遅延の取り込みの形 { .. })));
}

#[test]
fn peでないバイト列は署名が無いエラーになる() {
    assert!(matches!(PEの表::try_parseバイト列(&[0u8; 0x600]), Err(PEの表のparseError::PEの署名が無い { .. })));
}

#[test]
fn 動いているxtaskの実行ファイルはkernel32を取り込む() {
    let 実行ファイル = 絶対ファイルパス::try_from起動引数(std::env::current_exe().unwrap()).unwrap();
    let 表 = PEの表::try_readファイル(&実行ファイル).unwrap();
    assert!(表.取り込みの表().通常の取り込み().iter().any(|名前| 名前.大文字と小文字を区別せず等しいか("kernel32.dll")));
}
