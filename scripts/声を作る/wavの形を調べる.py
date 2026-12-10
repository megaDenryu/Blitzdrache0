"""WAV のバイト列が、声のフォルダーが受け取る形か調べる。外とやりとりしない。
受け取る形の表の正本は _doc/設計/人物定義の書き方.md の9節である。Rust の読み方(crates/blitz_audio の wavの中身def)と食い違ったときは Rust が正しい。
"""

import struct
from dataclasses import dataclass

整数のPCMの番号 = 1
拡張形式の番号 = 0xFFFE
基本の塊の長さ = 16
拡張形式の塊の長さ = 40
拡張形式の音声形式の位置 = 24
PCMの識別子 = bytes([0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71])
標本のビット数 = 16
標本化周波数の下限 = 8000
標本化周波数の上限 = 192000
見出しの長さ = 8


@dataclass(frozen=True)
class 受け取る形:
    チャンネルの数: int


@dataclass(frozen=True)
class 受け取れない形:
    理由: str


def parseバイト列(バイト列: bytes) -> 受け取る形 | 受け取れない形:
    """WAV のバイト列を調べる。受け取る形でなければ、どこがどう違うかを理由に書く。"""
    try:
        return _調べる(バイト列)
    except _wavの形の確認Error as 断り:
        return 受け取れない形(理由=str(断り))


class _wavの形の確認Error(Exception):
    pass


def _調べる(バイト列: bytes) -> 受け取る形:
    形式の塊: bytes | None = None
    データの塊: bytes | None = None
    for 名前, 中身 in _塊を順に読む(_riffの本体(バイト列)):
        if 形式の塊 is None and 名前 == b"fmt ":
            形式の塊 = 中身
        elif データの塊 is None and 名前 == b"data":
            データの塊 = 中身
    if 形式の塊 is None:
        raise _wavの形の確認Error("WAVとして読めない: fmtの塊が無い")
    if データの塊 is None:
        raise _wavの形の確認Error("WAVとして読めない: dataの塊が無い")
    形 = _形式を調べる(形式の塊)
    _標本を調べる(データの塊, 形)
    return 形


def _riffの本体(バイト列: bytes) -> bytes:
    if バイト列[0:4] != b"RIFF":
        raise _wavの形の確認Error("WAVとして読めない: 先頭がRIFFの塊でない")
    if len(バイト列) < 見出しの長さ:
        raise _wavの形の確認Error(f"WAVとして読めない: RIFFの塊が途中で切れている(宣言{見出しの長さ}バイト、残り{len(バイト列)}バイト)")
    宣言した長さ = struct.unpack_from("<I", バイト列, 4)[0]
    本体 = バイト列[見出しの長さ : 見出しの長さ + 宣言した長さ]
    if len(本体) < 宣言した長さ:
        raise _wavの形の確認Error(f"WAVとして読めない: RIFFの塊が途中で切れている(宣言{宣言した長さ}バイト、残り{len(本体)}バイト)")
    if 本体[0:4] != b"WAVE":
        raise _wavの形の確認Error("WAVとして読めない: RIFFの形式の種類がWAVEでない")
    return 本体[4:]


def _塊を順に読む(本体: bytes) -> list[tuple[bytes, bytes]]:
    塊List: list[tuple[bytes, bytes]] = []
    残り = 本体
    while 残り:
        if len(残り) < 見出しの長さ:
            raise _wavの形の確認Error(f"WAVとして読めない: 塊の見出しが途中で切れている(宣言{見出しの長さ}バイト、残り{len(残り)}バイト)")
        名前 = 残り[0:4]
        長さ = struct.unpack_from("<I", 残り, 4)[0]
        中身 = 残り[見出しの長さ : 見出しの長さ + 長さ]
        if len(中身) < 長さ:
            名前の文字 = 名前.decode("latin-1")
            raise _wavの形の確認Error(f"WAVとして読めない: {名前の文字}の塊が途中で切れている(宣言{長さ}バイト、残り{len(中身)}バイト)")
        塊List.append((名前, 中身))
        残り = 残り[見出しの長さ + 長さ + 長さ % 2 :]  # 長さが奇数の塊の後ろの詰め物の1バイトを飛ばす
    return 塊List


def _形式を調べる(塊: bytes) -> 受け取る形:
    if len(塊) < 基本の塊の長さ:
        raise _wavの形の確認Error(f"WAVとして読めない: fmtの塊が{len(塊)}バイトで、{基本の塊の長さ}バイト以上が要る")
    形式の番号, チャンネル, 毎秒の標本の数, _, ブロックの大きさ, ビット数 = struct.unpack_from("<HHIIHH", 塊, 0)
    _形式の番号を調べる(形式の番号, 塊)
    if ビット数 != 標本のビット数:
        raise _wavの形の確認Error(f"WAVの標本が{ビット数}ビットである(16ビットだけを受け取る)")
    if チャンネル not in (1, 2):
        raise _wavの形の確認Error(f"チャンネルの数は1か2でなければならない: {チャンネル}")
    if not 標本化周波数の下限 <= 毎秒の標本の数 <= 標本化周波数の上限:
        raise _wavの形の確認Error(f"標本化周波数は{標本化周波数の下限}以上{標本化周波数の上限}以下でなければならない: {毎秒の標本の数}")
    計算した大きさ = チャンネル * (標本のビット数 // 8)
    if ブロックの大きさ != 計算した大きさ:
        raise _wavの形の確認Error(f"WAVの1組の標本の大きさの宣言({ブロックの大きさ}バイト)が、計算した値({計算した大きさ}バイト)と合わない")
    return 受け取る形(チャンネルの数=チャンネル)


def _形式の番号を調べる(形式の番号: int, 塊: bytes) -> None:
    if 形式の番号 == 整数のPCMの番号:
        return
    if 形式の番号 != 拡張形式の番号:
        raise _wavの形の確認Error(f"WAVの形式の番号{形式の番号}は受け取れない(整数のPCMの1か、拡張形式だけを受け取る)")
    音声形式 = 塊[拡張形式の音声形式の位置 : 拡張形式の音声形式の位置 + len(PCMの識別子)]
    if len(音声形式) < len(PCMの識別子):
        raise _wavの形の確認Error(f"WAVとして読めない: fmtの塊が{len(塊)}バイトで、{拡張形式の塊の長さ}バイト以上が要る")
    if 音声形式 != PCMの識別子:
        raise _wavの形の確認Error("WAVの拡張形式の音声形式がPCMでない")


def _標本を調べる(データの塊: bytes, 形: 受け取る形) -> None:
    if len(データの塊) % 2 != 0:
        raise _wavの形の確認Error(f"WAVのdataの塊{len(データの塊)}バイトが、16ビットの標本の途中で終わっている")
    標本の数 = len(データの塊) // 2
    if 標本の数 == 0:
        raise _wavの形の確認Error("音声データが空である(dataの塊に標本が無い)")
    if 標本の数 % 形.チャンネルの数 != 0:
        raise _wavの形の確認Error(f"標本の数{標本の数}がチャンネルの数{形.チャンネルの数}の倍数でない")
