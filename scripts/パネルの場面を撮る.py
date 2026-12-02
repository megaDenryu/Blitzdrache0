"""パネルの場面を撮る: モデル編集のパネル(前の名前は「形の層の一覧」)を、正準の一仕事のとおりに OS の入力で進め、場面ごとに画面を撮る。

Windows 専用である(ctypes で Win32 の入力と画面の取り込みを呼ぶ。標準ライブラリだけで動く)。
使い方: python scripts/パネルの場面を撮る.py <エディターの実行ファイル> <書き出し先のフォルダー>
場面の数は場面の表(変数 `場面List`)が決める。書き出し先に、場面ごとの「<場面の名前>_全体.png」(クライアント領域の全体)と「<場面の名前>_パネル.png」(パネルの切り出し)を書く。
エディターの中には撮る仕組みを持たせない。実行ファイルを起動し、クリック・キー・文字で場面へ進め、画面を取り込む。
走らせる間、利用者ごとのエディターの設定フォルダーを退避して初めて起動した状態にし、終わったら元に戻す。
退避した設定は、書き出し先の下の「設定の控え」にも書く。走らせる途中で強制終了されても、次に走らせたときに先に戻す。
場面に着いたかは、書き出した画像を人が見て判断する。このスクリプトは画像の中身を判定しない。

前提: 主ディスプレイの表示倍率(OS の拡大率)が 100% であること。倍率が違うと部品の大きさが変わり、押す位置がずれる。
走らせる間は、マウスとキーボードに触れず、同じ設定フォルダーを使うほかのエディターを開かない。
入力を送る前に、エディターのウインドウが前面にあることを確かめ、前面にできなければ入力を送らずに止まる。

画面の作りが変わったときに直すのは、「エディターの側の値の写し」(ウインドウの題名・プロジェクトの目印の版・設定のフォルダーとファイルの名前)と、
「場面の表」(変数 `場面List` と、その前の定数)である。押す位置・切り出しの矩形・待ち秒は場面の表に、エディターのコードが決める名前と版は写しにある。
座標は、クライアント領域の左上を原点にした物理画素で書く。クライアント領域は 1536 × 960 に揃えてから操作する。
"""

import contextlib
import ctypes
import json
import os
import shutil
import struct
import subprocess
import sys
import time
import uuid
import zlib
from ctypes import wintypes
from dataclasses import dataclass
from pathlib import Path


# ---------------------------------------------------------------------------
# 型: 座標・操作・場面
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class 点:
    x: int
    y: int


@dataclass(frozen=True)
class 矩形:
    左: int
    上: int
    幅: int
    高さ: int


@dataclass(frozen=True)
class クリック:
    見出し: str
    位置: 点


@dataclass(frozen=True)
class ドラッグ:
    """左ボタンを始点で押し、終点まで動かして離す。枠の境を動かして枠の大きさを変えるときに使う。"""
    見出し: str
    始点: 点
    終点: 点


@dataclass(frozen=True)
class ホイールを回す:
    """位置にカーソルを置き、ホイールを回す。ノッチ数が負なら奥(下へスクロールする向き)へ回す。"""
    見出し: str
    位置: 点
    ノッチ数: int


@dataclass(frozen=True)
class カーソルを脇へ動かす:
    """押した所に出る吹き出しの説明を消すため、何も無い所へカーソルを動かす。"""


@dataclass(frozen=True)
class 待つ:
    """画面の上に一時的に出るお知らせなどが消え、画面の配置が元へ戻るのを待つ。"""
    見出し: str
    秒: float


@dataclass(frozen=True)
class 欄に数を入れて確定する:
    """位置の数の欄を押して書き換えの状態にし、全部を選んで文字を打ち替え、Enter で確定する。"""
    見出し: str
    位置: 点
    入れる文字: str


@dataclass(frozen=True)
class 画面でファイル名を入れて確定する:
    """OS 標準の保存先を選ぶ画面と開くファイルを選ぶ画面は、プロジェクトフォルダーを最初の場所にして出る。ファイル名だけを入れて Enter を押す。"""
    見出し: str
    ファイル名: str  # 同じ名前を2回入れると上書きの確認が出るので、2つ目のモデルを作る場面は別の名前を渡す


@dataclass(frozen=True)
class キーを押す:
    """エディターが前面にあるとき、仮想キーを1回押して離す。ショートカットキーの確かめに使う。"""
    見出し: str
    仮想キー: int


操作 = クリック | ドラッグ | ホイールを回す | カーソルを脇へ動かす | 待つ | 欄に数を入れて確定する | 画面でファイル名を入れて確定する | キーを押す


@dataclass(frozen=True)
class 場面:
    名前: str
    操作List: tuple[操作, ...]
    撮るまでの待ち秒: float
    パネルの矩形: 矩形


# ---------------------------------------------------------------------------
# エディターの側の値の写し(エディターのコードが決める値。エディターの側が変わったら、ここを直す)
# ---------------------------------------------------------------------------

エディターのウインドウの題名の一部 = "Blitzdrache0 エディター"  # crates/blitz_editor_view/src/ウィンドウの題名def.rs
プロジェクトの目印のリリースバージョン = 0  # crates/blitz_editor/src/プロジェクトの目印def/目印の保存の形def.rs
プロジェクトの目印の開発バージョン = 2  # 同上。エディターは同じ版の目印だけを開く
設定フォルダーの名前 = "Blitzdrache0Editor"  # crates/blitz_editor_core/src/エディターの利用者ごとの設定のパスの宣言.rs
初めての起動へ戻すために退ける設定のファイルList = ("パネルの並べ方.json", "ツールバーの構成.json")


# ---------------------------------------------------------------------------
# 場面の表(押す位置は、撮った画像を見て決めた値。画面の作りが変わったら、押す位置と切り出しの矩形を直す)
# ---------------------------------------------------------------------------

クライアント領域の寸法 = (1536, 960)

層を足すボタンの位置 = 点(1194, 128)
メニューの鏡像の位置 = 点(753, 204)
メニューの面取りの位置 = 点(760, 237)
メニューの手動編集の位置 = 点(767, 270)
層の行の位置_上から = {1: 点(1250, 169), 2: 点(1250, 210), 3: 点(1250, 251)}  # 層が3つのときの、上から1行目・2行目・3行目の押す位置(行の間に差し込み先の枠が入る。3行目は元の形の層)
新しく作るボタンの位置 = 点(1242, 99)  # モデルを選んでいないとき(選び箱の文字が長いと、ボタンは右へずれる)
閉じるボタンの位置 = 点(1442, 99)
鏡の面の位置の欄の位置 = 点(1054, 611)  # 鏡像の層を選んだとき(案内の文が長くなり、継ぎ目などの欄が増えた)
保存するボタンの位置 = 点(1371, 99)  # 選び箱の文字が「*撮影用.blitzmodel」でも「*撮影用2.blitzmodel」でも押せる位置
お知らせが出ているときの保存するボタンの位置 = 点(1371, 139)  # 19 の後は、シーンビューを映せなかったお知らせの欄が出たままで、パネルが40画素下がっている
面取りの幅の欄の位置 = 点(1057, 435)  # 面取りの層を選んだとき
面取りの分割数の欄の位置 = 点(1045, 497)
鏡像の欄を下へ送るノッチ数 = -10  # 切り落としと残す側の欄までが見えるまで
手動編集が鏡像の上のときの下へボタンの位置 = 点(1297, 465)  # 選んだ層の欄の「この層を消す」の行。鏡像の層より上にあると、積む順の案内の文が3行入る
手動編集が鏡像の上のときの面ボタンの位置 = 点(1144, 529)
手動編集が鏡像の上のときの押し出すボタンの位置 = 点(1159, 642)
手動編集が鏡像の下のときの上へボタンの位置 = 点(1241, 441)  # 映している範囲の境の行が出て、一番上のときより欄が28画素下がる
手動編集が鏡像の下のときの面ボタンの位置 = 点(1144, 505)
手動編集が鏡像の下のときの押し出すボタンの位置 = 点(1159, 618)
鏡の面を全部切り落とす位置 = "0.5"  # 鏡像の層は足すとき座標が大きい側を残すので、箱の右端へ置くと全部切り落とされ、上の手動編集の層が当て先を失う
鏡の面を箱の外側へ置く位置 = "-0.5"  # 箱は X が -0.5 から 0.5。鏡像の層は足すとき座標が大きい側を残すので、箱の左端へ置くと、箱は全部残り、鏡の像が左に並ぶ(右端の 0.5 へ置くと全部切り落とされる)
シーンビューの箱の面の位置 = 点(710, 395)  # 箱の手前の面
シーンビューの像の側の面の位置 = 点(580, 395)  # 左に並ぶ鏡の像の手前の面。頂点のギズモの矢印(箱の面から右へ伸びる)に重ならない位置
当て先を失った層があるときの2行目のチェックボックスの位置 = 点(1043, 283)  # 見出しの下に「当て先を失った層」の行が1行増え、シーンビューを映せなかったお知らせの欄も出て、層の行が下がる。2行目は鏡像の層
最終結果まで表示を切り替えるキー = 0x54  # T の仮想キー。説明書の7章のショートカットの表と、エディターのキーの割り当てに合わせる
お知らせが消えるまでの待ち秒 = 5.0  # 保存すると、画面の上にお知らせの欄が出て、配置が40画素下がる。消えるまで押す位置が違う
層が多いときに足す層の数 = 6  # 12 の場面で、手動編集の層を足す回数。層の行の領域が4割で止まり、スクロールの棒が出るまでの数
撮影用のモデルのファイル名 = "撮影用.blitzmodel"
二つ目の撮影用のモデルのファイル名 = "撮影用2.blitzmodel"
三つ目の撮影用のモデルのファイル名 = "撮影用3.blitzmodel"
脇の位置 = 点(700, 900)
パネルの矩形_通常 = 矩形(1000, 45, 536, 720)
パネルの矩形_メニューを開いた = 矩形(672, 45, 864, 720)
パネルの矩形_お知らせが出ている = 矩形(1000, 85, 536, 685)  # お知らせの欄(約40画素)が出ている間は、パネルが40画素下がり、下端は5画素下がる(765から770)


def 層を足す操作List(項目の見出し: str, 項目の位置: 点) -> tuple[操作, ...]:
    """「層を足す」を押し、開いたメニューの項目を押す。項目を押すと、層が足されてメニューが閉じる。"""
    return (クリック("層を足す", 層を足すボタンの位置), クリック(f"メニューの{項目の見出し}", 項目の位置))


場面List: tuple[場面, ...] = (
    # 場面の名前(画像のファイル名)は、前の回の評価の画像と比べるため、パネルの文言が変わっても変えない。
    場面("01_何も映していない", (クリック("インスペクターの枠の+", 点(1159, 60)), クリック("モデル編集", 点(1195, 259)), カーソルを脇へ動かす()), 1.0, 矩形(1000, 45, 536, 460)),
    場面("02_新しく作った直後", (ドラッグ("枠の境を下へ", 点(1268, 503), 点(1268, 760)), クリック("新しく作る", 新しく作るボタンの位置), 画面でファイル名を入れて確定する("保存先を選ぶ画面", 撮影用のモデルのファイル名), カーソルを脇へ動かす()), 1.0, パネルの矩形_通常),
    場面("03_層を足すメニュー", (クリック("層を足す", 層を足すボタンの位置), カーソルを脇へ動かす()), 1.0, パネルの矩形_メニューを開いた),
    場面("04_鏡に映す層を足した後", (クリック("メニューの鏡像", メニューの鏡像の位置), カーソルを脇へ動かす()), 1.0, パネルの矩形_通常),
    場面("04の2_手作業の箱を足した直後", (*層を足す操作List("手動編集", メニューの手動編集の位置), カーソルを脇へ動かす()), 1.0, パネルの矩形_通常),
    場面("05_下の層を選んだとき", (クリック("2 鏡像の行", 層の行の位置_上から[2]), カーソルを脇へ動かす()), 1.0, パネルの矩形_通常),
    場面("06_面を選んだ後", (クリック("3 手動編集の行", 層の行の位置_上から[1]), クリック("面", 手動編集が鏡像の上のときの面ボタンの位置), クリック("シーンビューの箱の面", シーンビューの箱の面の位置), カーソルを脇へ動かす()), 1.0, パネルの矩形_通常),
    場面("07_押し出した後", (クリック("押し出す", 手動編集が鏡像の上のときの押し出すボタンの位置), カーソルを脇へ動かす()), 1.0, パネルの矩形_通常),
    場面("08_骨格の欄を開いた", (ホイールを回す("選んだ層の欄を下へ", 点(1268, 600), -15), クリック("骨格の欄の折り畳み見出し", 点(1160, 734)), ホイールを回す("開いた骨格の欄を下へ", 点(1268, 600), -30), カーソルを脇へ動かす()), 1.0, パネルの矩形_通常),
    場面("09_鏡の面の位置を変えた後", (ホイールを回す("欄を上へ戻す", 点(1268, 600), 45), クリック("2 鏡像の行", 層の行の位置_上から[2]), 欄に数を入れて確定する("鏡の面の位置の欄", 鏡の面の位置の欄の位置, 鏡の面を箱の外側へ置く位置), カーソルを脇へ動かす()), 1.0, パネルの矩形_通常),
    場面("10_途中の層を選んで層を足すメニュー", (クリック("層を足す", 層を足すボタンの位置), カーソルを脇へ動かす()), 1.0, パネルの矩形_メニューを開いた),
    場面("11_途中に足した後", (クリック("メニューの面取り", メニューの面取りの位置), カーソルを脇へ動かす()), 1.0, パネルの矩形_通常),
    場面("12_層が多いとき", (*層を足す操作List("手動編集", メニューの手動編集の位置) * 層が多いときに足す層の数, カーソルを脇へ動かす()), 1.0, パネルの矩形_通常),
    場面("13_保存した後", (クリック("保存する", 保存するボタンの位置), カーソルを脇へ動かす()), 1.0, パネルの矩形_お知らせが出ている),
    場面("14_開き直した後", (待つ("保存のお知らせが消えるのを待つ", お知らせが消えるまでの待ち秒), クリック("閉じる", 閉じるボタンの位置), クリック("開く", 点(1321, 99)), 画面でファイル名を入れて確定する("開くファイルを選ぶ画面", 撮影用のモデルのファイル名), カーソルを脇へ動かす()), 1.0, パネルの矩形_通常),
    # 15 以降は、14 で開き直したモデルを閉じ、2つ目のモデルを新しく作って、3層(元の形・鏡像・手動編集)で進める。
    場面("15_層を並べ替えた後", (
        クリック("閉じる", 閉じるボタンの位置), クリック("新しく作る", 新しく作るボタンの位置),
        画面でファイル名を入れて確定する("2つ目のモデルの保存先を選ぶ画面", 二つ目の撮影用のモデルのファイル名),
        *層を足す操作List("鏡像", メニューの鏡像の位置), *層を足す操作List("手動編集", メニューの手動編集の位置),
        クリック("2 鏡像の行", 層の行の位置_上から[2]), 欄に数を入れて確定する("鏡の面の位置の欄", 鏡の面の位置の欄の位置, 鏡の面を箱の外側へ置く位置),
        クリック("3 手動編集の行", 層の行の位置_上から[1]), クリック("下へ", 手動編集が鏡像の上のときの下へボタンの位置), カーソルを脇へ動かす(),
    ), 1.0, パネルの矩形_通常),
    場面("16_鏡像の下の手動編集で押し出した後", (
        クリック("面", 手動編集が鏡像の下のときの面ボタンの位置), クリック("シーンビューの箱の面", シーンビューの箱の面の位置),
        クリック("押し出す", 手動編集が鏡像の下のときの押し出すボタンの位置), カーソルを脇へ動かす(),
    ), 1.0, パネルの矩形_通常),
    場面("17_最終結果まで表示を切ったとき", (キーを押す("T", 最終結果まで表示を切り替えるキー), カーソルを脇へ動かす()), 1.0, パネルの矩形_通常),
    場面("18_当て先を失ったとき", (
        キーを押す("T で最終結果まで表示を戻す", 最終結果まで表示を切り替えるキー), クリック("上へ", 手動編集が鏡像の下のときの上へボタンの位置),
        クリック("鏡の像の側の面", シーンビューの像の側の面の位置), クリック("押し出す", 手動編集が鏡像の上のときの押し出すボタンの位置),
        クリック("2 鏡像の行", 層の行の位置_上から[2]), 欄に数を入れて確定する("鏡の面の位置の欄", 鏡の面の位置の欄の位置, 鏡の面を全部切り落とす位置),
        カーソルを脇へ動かす(),
    ), 1.0, パネルの矩形_お知らせが出ている),
    場面("19_層を効かせなくした後", (クリック("2 鏡像のチェックの箱", 当て先を失った層があるときの2行目のチェックボックスの位置), カーソルを脇へ動かす()), 1.0, パネルの矩形_お知らせが出ている),
    # 20 以降は、2つ目のモデルを保存して閉じ、3つ目のモデルを新しく作って、元の形・面取り・鏡像で進める。
    場面("20_面取りの分割数を上げた後", (
        クリック("保存する", お知らせが出ているときの保存するボタンの位置), 待つ("保存のお知らせが消えるのを待つ", お知らせが消えるまでの待ち秒),
        クリック("閉じる", 閉じるボタンの位置), クリック("新しく作る", 新しく作るボタンの位置),
        画面でファイル名を入れて確定する("3つ目のモデルの保存先を選ぶ画面", 三つ目の撮影用のモデルのファイル名),
        *層を足す操作List("面取り", メニューの面取りの位置),
        欄に数を入れて確定する("面取りの幅の欄", 面取りの幅の欄の位置, "0.2"),
        欄に数を入れて確定する("面取りの丸みを分ける数の欄", 面取りの分割数の欄の位置, "4"), カーソルを脇へ動かす(),
    ), 1.0, パネルの矩形_通常),
    場面("21_鏡像の継ぎ目と切り落とし", (
        *層を足す操作List("鏡像", メニューの鏡像の位置),
        欄に数を入れて確定する("鏡の面の位置の欄", 鏡の面の位置の欄の位置, "0.25"),
        ホイールを回す("選んだ層の欄を下へ", 点(1268, 600), 鏡像の欄を下へ送るノッチ数), カーソルを脇へ動かす(),
    ), 1.0, パネルの矩形_通常),
)


# ---------------------------------------------------------------------------
# Win32 の宣言
# ---------------------------------------------------------------------------

user32 = ctypes.WinDLL("user32", use_last_error=True)
gdi32 = ctypes.WinDLL("gdi32", use_last_error=True)
kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)

SRCCOPY = 0x00CC0020
CAPTUREBLT = 0x40000000
DIB_RGB_COLORS = 0
SW_RESTORE = 9
SWP_SHOWWINDOW = 0x0040
WM_CLOSE = 0x0010
INPUT_MOUSE = 0
INPUT_KEYBOARD = 1
MOUSEEVENTF_MOVE = 0x0001
MOUSEEVENTF_LEFTDOWN = 0x0002
MOUSEEVENTF_LEFTUP = 0x0004
MOUSEEVENTF_WHEEL = 0x0800
MOUSEEVENTF_ABSOLUTE = 0x8000
ホイールの1ノッチ = 120
KEYEVENTF_KEYUP = 0x0002
KEYEVENTF_UNICODE = 0x0004
VK_RETURN = 0x0D
VK_CONTROL = 0x11
VK_A = 0x41
SM_CXSCREEN = 0
SM_CYSCREEN = 1


class MOUSEINPUT(ctypes.Structure):
    _fields_ = [("dx", wintypes.LONG), ("dy", wintypes.LONG), ("mouseData", wintypes.DWORD), ("dwFlags", wintypes.DWORD), ("time", wintypes.DWORD), ("dwExtraInfo", ctypes.c_size_t)]


class KEYBDINPUT(ctypes.Structure):
    _fields_ = [("wVk", wintypes.WORD), ("wScan", wintypes.WORD), ("dwFlags", wintypes.DWORD), ("time", wintypes.DWORD), ("dwExtraInfo", ctypes.c_size_t)]


class INPUTの中身(ctypes.Union):
    _fields_ = [("mi", MOUSEINPUT), ("ki", KEYBDINPUT)]


class INPUT(ctypes.Structure):
    _fields_ = [("type", wintypes.DWORD), ("中身", INPUTの中身)]


class BITMAPINFOHEADER(ctypes.Structure):
    _fields_ = [
        ("biSize", wintypes.DWORD), ("biWidth", wintypes.LONG), ("biHeight", wintypes.LONG), ("biPlanes", wintypes.WORD),
        ("biBitCount", wintypes.WORD), ("biCompression", wintypes.DWORD), ("biSizeImage", wintypes.DWORD),
        ("biXPelsPerMeter", wintypes.LONG), ("biYPelsPerMeter", wintypes.LONG), ("biClrUsed", wintypes.DWORD), ("biClrImportant", wintypes.DWORD),
    ]


ウインドウの列挙の型 = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)


def Win32の関数の型を宣言する():
    """64 ビットでハンドルが切り詰められないよう、使う関数の引数と戻り値の型を宣言する。"""
    user32.EnumWindows.argtypes = [ウインドウの列挙の型, wintypes.LPARAM]
    user32.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
    user32.GetWindowTextW.argtypes = [wintypes.HWND, wintypes.LPWSTR, ctypes.c_int]
    user32.GetClassNameW.argtypes = [wintypes.HWND, wintypes.LPWSTR, ctypes.c_int]
    user32.IsWindowVisible.argtypes = [wintypes.HWND]
    user32.GetClientRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
    user32.GetWindowRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
    user32.ClientToScreen.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.POINT)]
    user32.SetWindowPos.argtypes = [wintypes.HWND, wintypes.HWND, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_int, wintypes.UINT]
    user32.ShowWindow.argtypes = [wintypes.HWND, ctypes.c_int]
    user32.SetForegroundWindow.argtypes = [wintypes.HWND]
    user32.BringWindowToTop.argtypes = [wintypes.HWND]
    user32.GetForegroundWindow.restype = wintypes.HWND
    user32.GetWindowThreadProcessId.restype = wintypes.DWORD
    user32.AttachThreadInput.argtypes = [wintypes.DWORD, wintypes.DWORD, wintypes.BOOL]
    user32.PostMessageW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM]
    user32.SendInput.argtypes = [wintypes.UINT, ctypes.POINTER(INPUT), ctypes.c_int]
    user32.GetDC.argtypes = [wintypes.HWND]
    user32.GetDC.restype = wintypes.HDC
    user32.ReleaseDC.argtypes = [wintypes.HWND, wintypes.HDC]
    gdi32.CreateCompatibleDC.argtypes = [wintypes.HDC]
    gdi32.CreateCompatibleDC.restype = wintypes.HDC
    gdi32.CreateCompatibleBitmap.argtypes = [wintypes.HDC, ctypes.c_int, ctypes.c_int]
    gdi32.CreateCompatibleBitmap.restype = wintypes.HBITMAP
    gdi32.SelectObject.argtypes = [wintypes.HDC, wintypes.HGDIOBJ]
    gdi32.SelectObject.restype = wintypes.HGDIOBJ
    gdi32.BitBlt.argtypes = [wintypes.HDC, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_int, wintypes.HDC, ctypes.c_int, ctypes.c_int, wintypes.DWORD]
    gdi32.GetDIBits.argtypes = [wintypes.HDC, wintypes.HBITMAP, wintypes.UINT, wintypes.UINT, ctypes.c_void_p, ctypes.c_void_p, wintypes.UINT]
    gdi32.DeleteObject.argtypes = [wintypes.HGDIOBJ]
    gdi32.DeleteDC.argtypes = [wintypes.HDC]


# ---------------------------------------------------------------------------
# 止まったことを知らせる型
# ---------------------------------------------------------------------------

class 場面の撮影Error(Exception):
    """場面を撮る途中(起動・操作・画面の取り込み・設定の退避と復元)で、続けられない理由で止まったことを表す。"""


# ---------------------------------------------------------------------------
# ウインドウ
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class ウインドウの情報:
    ハンドル: int
    題名: str
    クラス名: str


def readウインドウのプロセス番号(ハンドル: int) -> int:
    プロセス番号 = wintypes.DWORD()
    user32.GetWindowThreadProcessId(ハンドル, ctypes.byref(プロセス番号))
    return プロセス番号.value


def readプロセスが表示中のウインドウList(プロセス番号: int) -> list[ウインドウの情報]:
    """指定したプロセスが持つ、表示中の最上位のウインドウを列挙する。"""
    結果List: list[ウインドウの情報] = []

    def ウインドウを結果Listへ足す(ハンドル, _引数) -> bool:
        if readウインドウのプロセス番号(ハンドル) == プロセス番号 and user32.IsWindowVisible(ハンドル):
            題名 = ctypes.create_unicode_buffer(256)
            クラス名 = ctypes.create_unicode_buffer(256)
            user32.GetWindowTextW(ハンドル, 題名, 256)
            user32.GetClassNameW(ハンドル, クラス名, 256)
            結果List.append(ウインドウの情報(int(ハンドル), 題名.value, クラス名.value))
        return True

    user32.EnumWindows(ウインドウの列挙の型(ウインドウを結果Listへ足す), 0)
    return 結果List


def findメインのウインドウ(プロセス番号: int, 待つ上限秒: float) -> int:
    """題名に `エディターのウインドウの題名の一部` を含むウインドウが現れるまで待ち、ハンドルを返す。"""
    締め切り = time.monotonic() + 待つ上限秒
    while time.monotonic() < 締め切り:
        for 情報 in readプロセスが表示中のウインドウList(プロセス番号):
            if エディターのウインドウの題名の一部 in 情報.題名:
                return 情報.ハンドル
        time.sleep(0.3)
    raise 場面の撮影Error("エディターのメインのウインドウが現れなかった")


def findダイアログ(プロセス番号: int, 待つ上限秒: float) -> int | None:
    """エディターのプロセスが持つ OS 標準のダイアログ(クラス名 #32770)が現れるまで待つ。現れなければ None を返す。"""
    締め切り = time.monotonic() + 待つ上限秒
    while True:
        for 情報 in readプロセスが表示中のウインドウList(プロセス番号):
            if 情報.クラス名 == "#32770":
                return 情報.ハンドル
        if time.monotonic() >= 締め切り:
            return None
        time.sleep(0.2)


def readクライアント領域の寸法(ハンドル: int) -> tuple[int, int]:
    矩形の値 = wintypes.RECT()
    user32.GetClientRect(ハンドル, ctypes.byref(矩形の値))
    return (矩形の値.right - 矩形の値.left, 矩形の値.bottom - 矩形の値.top)


def readクライアント領域の原点(ハンドル: int) -> 点:
    原点 = wintypes.POINT(0, 0)
    user32.ClientToScreen(ハンドル, ctypes.byref(原点))
    return 点(原点.x, 原点.y)


def 前面にする(ハンドル: int):
    """別のプロセスのウインドウを前面へ出すため、今の前面のウインドウの入力と自分の入力をつなぐ。
    Alt の押し離しで前面にする方法は、直後の1文字が Alt のメニューの合図に取られて落ちるので使わない。"""
    今の前面 = user32.GetForegroundWindow()
    前面のスレッド = user32.GetWindowThreadProcessId(今の前面, None)
    自分のスレッド = kernel32.GetCurrentThreadId()
    user32.AttachThreadInput(自分のスレッド, 前面のスレッド, True)
    user32.ShowWindow(ハンドル, SW_RESTORE)
    user32.BringWindowToTop(ハンドル)
    user32.SetForegroundWindow(ハンドル)
    user32.AttachThreadInput(自分のスレッド, 前面のスレッド, False)
    time.sleep(0.4)


def 前面のウインドウが指定のプロセスのものか(プロセス番号: int) -> bool:
    前面 = user32.GetForegroundWindow()
    return bool(前面) and readウインドウのプロセス番号(前面) == プロセス番号


def checkウインドウが前面か(ハンドル: int):
    """入力を送る前に、送る先のウインドウが前面にあることを確かめる。違えばほかのアプリへ入力が届くので止まる。"""
    if user32.GetForegroundWindow() != ハンドル:
        raise 場面の撮影Error("送る先のウインドウが前面になく、入力を送らずに止まった")


def checkエディターのウインドウが前面か(エディター: "実行中のエディター"):
    """前面がエディターのプロセスのウインドウでなければ前面にし、それでもできなければ入力を送らずに止まる。"""
    プロセス番号 = エディター.プロセス.pid
    if 前面のウインドウが指定のプロセスのものか(プロセス番号):
        return
    前面にする(エディター.ハンドル)
    if not 前面のウインドウが指定のプロセスのものか(プロセス番号):
        raise 場面の撮影Error("エディターのウインドウを前面にできず、入力を送らずに止まった")


def クライアント領域の寸法を揃える(ハンドル: int, 幅: int, 高さ: int):
    """枠の太さを測って、クライアント領域がちょうど 幅 × 高さ になる外形へ直す。"""
    user32.ShowWindow(ハンドル, SW_RESTORE)
    for _ in range(4):
        ウインドウの外形 = wintypes.RECT()
        user32.GetWindowRect(ハンドル, ctypes.byref(ウインドウの外形))
        今のクライアント領域の寸法 = readクライアント領域の寸法(ハンドル)
        枠の幅 = (ウインドウの外形.right - ウインドウの外形.left) - 今のクライアント領域の寸法[0]
        枠の高さ = (ウインドウの外形.bottom - ウインドウの外形.top) - 今のクライアント領域の寸法[1]
        user32.SetWindowPos(ハンドル, None, 8, 8, 幅 + 枠の幅, 高さ + 枠の高さ, SWP_SHOWWINDOW)
        time.sleep(0.7)
        if readクライアント領域の寸法(ハンドル) == (幅, 高さ):
            return
    raise 場面の撮影Error(f"クライアント領域を {幅} × {高さ} に揃えられなかった(今は {readクライアント領域の寸法(ハンドル)})")


# ---------------------------------------------------------------------------
# 入力(マウスとキーボード)
# ---------------------------------------------------------------------------

def 入力を送る(入力List: list[INPUT]):
    配列 = (INPUT * len(入力List))(*入力List)
    if user32.SendInput(len(入力List), 配列, ctypes.sizeof(INPUT)) != len(入力List):
        raise 場面の撮影Error("SendInput が入力を受け付けなかった")


def マウスの入力を作る(フラグ: int, x: int = 0, y: int = 0, データ: int = 0) -> INPUT:
    return INPUT(INPUT_MOUSE, INPUTの中身(mi=MOUSEINPUT(x, y, データ & 0xFFFFFFFF, フラグ, 0, 0)))


def カーソルを動かす(画面の位置: 点):
    """主ディスプレイの座標(物理画素)へカーソルを動かす。"""
    幅 = user32.GetSystemMetrics(SM_CXSCREEN)
    高さ = user32.GetSystemMetrics(SM_CYSCREEN)
    正規化x = round(画面の位置.x * 65535 / (幅 - 1))
    正規化y = round(画面の位置.y * 65535 / (高さ - 1))
    入力を送る([マウスの入力を作る(MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE, 正規化x, 正規化y)])
    time.sleep(0.25)


def 左ボタンを押したまま動かす(始点: 点, 終点: 点):
    """始点で押し、数回に分けて終点まで動かし、離す。egui が動きを拾えるよう、動きごとに待つ。"""
    カーソルを動かす(始点)
    入力を送る([マウスの入力を作る(MOUSEEVENTF_LEFTDOWN)])
    time.sleep(0.2)
    for 割合 in (0.25, 0.5, 0.75, 1.0):
        カーソルを動かす(点(round(始点.x + (終点.x - 始点.x) * 割合), round(始点.y + (終点.y - 始点.y) * 割合)))
    入力を送る([マウスの入力を作る(MOUSEEVENTF_LEFTUP)])
    time.sleep(0.6)


def ホイールのノッチを送る(ノッチ数: int):
    for _ in range(abs(ノッチ数)):
        向き = 1 if ノッチ数 > 0 else -1
        入力を送る([マウスの入力を作る(MOUSEEVENTF_WHEEL, データ=向き * ホイールの1ノッチ)])
        time.sleep(0.1)
    time.sleep(0.5)


def 左ボタンを押して離す():
    入力を送る([マウスの入力を作る(MOUSEEVENTF_LEFTDOWN)])
    time.sleep(0.1)
    入力を送る([マウスの入力を作る(MOUSEEVENTF_LEFTUP)])
    time.sleep(0.5)


def キーの入力を作る(仮想キー: int, 離すか: bool) -> INPUT:
    フラグ = KEYEVENTF_KEYUP if 離すか else 0
    return INPUT(INPUT_KEYBOARD, INPUTの中身(ki=KEYBDINPUT(仮想キー, 0, フラグ, 0, 0)))


def 文字の入力を作る(文字: str, 離すか: bool) -> INPUT:
    フラグ = KEYEVENTF_UNICODE | (KEYEVENTF_KEYUP if 離すか else 0)
    return INPUT(INPUT_KEYBOARD, INPUTの中身(ki=KEYBDINPUT(0, ord(文字), フラグ, 0, 0)))


def 文字列を打つ(文字列: str):
    for 文字 in 文字列:
        入力を送る([文字の入力を作る(文字, False), 文字の入力を作る(文字, True)])
        time.sleep(0.02)
    time.sleep(0.3)


def 全部を選ぶ():
    """Ctrl+A。入力欄の中身を全部選び、次に打つ文字で置き換えられるようにする。"""
    入力を送る([キーの入力を作る(VK_CONTROL, False), キーの入力を作る(VK_A, False), キーの入力を作る(VK_A, True), キーの入力を作る(VK_CONTROL, True)])
    time.sleep(0.3)


def キーを押して離す(仮想キー: int):
    入力を送る([キーの入力を作る(仮想キー, False)])
    time.sleep(0.1)
    入力を送る([キーの入力を作る(仮想キー, True)])
    time.sleep(0.5)


def Enterを押す():
    入力を送る([キーの入力を作る(VK_RETURN, False), キーの入力を作る(VK_RETURN, True)])
    time.sleep(0.5)


# ---------------------------------------------------------------------------
# 画面の取り込みと PNG
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class 画像:
    幅: int
    高さ: int
    RGB: bytes

    def 範囲を切り出した画像(self, 範囲: 矩形) -> "画像":
        if 範囲.左 < 0 or 範囲.上 < 0 or 範囲.左 + 範囲.幅 > self.幅 or 範囲.上 + 範囲.高さ > self.高さ:
            raise 場面の撮影Error(f"切り出しの範囲 {範囲} が画像 {self.幅} × {self.高さ} の外にある")
        行List = []
        for 行 in range(範囲.上, 範囲.上 + 範囲.高さ):
            始め = (行 * self.幅 + 範囲.左) * 3
            行List.append(self.RGB[始め:始め + 範囲.幅 * 3])
        return 画像(範囲.幅, 範囲.高さ, b"".join(行List))


def read画面の領域(左: int, 上: int, 幅: int, 高さ: int) -> 画像:
    """画面の指定の領域を取り込み、RGB の画像にする。"""
    画面の描画先 = user32.GetDC(None)
    メモリ上の描画先 = gdi32.CreateCompatibleDC(画面の描画先)
    ビットマップ = gdi32.CreateCompatibleBitmap(画面の描画先, 幅, 高さ)
    古いオブジェクト = gdi32.SelectObject(メモリ上の描画先, ビットマップ)
    try:
        if not gdi32.BitBlt(メモリ上の描画先, 0, 0, 幅, 高さ, 画面の描画先, 左, 上, SRCCOPY | CAPTUREBLT):
            raise 場面の撮影Error("画面の取り込み(BitBlt)に失敗した")
        return fromBGRAの画素(メモリ上の描画先, ビットマップ, 幅, 高さ)
    finally:
        gdi32.SelectObject(メモリ上の描画先, 古いオブジェクト)
        gdi32.DeleteObject(ビットマップ)
        gdi32.DeleteDC(メモリ上の描画先)
        user32.ReleaseDC(None, 画面の描画先)


def fromBGRAの画素(メモリ上の描画先, ビットマップ, 幅: int, 高さ: int) -> 画像:
    情報 = BITMAPINFOHEADER(ctypes.sizeof(BITMAPINFOHEADER), 幅, -高さ, 1, 32, 0, 0, 0, 0, 0, 0)
    バッファ = ctypes.create_string_buffer(幅 * 高さ * 4)
    if gdi32.GetDIBits(メモリ上の描画先, ビットマップ, 0, 高さ, バッファ, ctypes.byref(情報), DIB_RGB_COLORS) != 高さ:
        raise 場面の撮影Error("画素の読み出し(GetDIBits)に失敗した")
    BGRAの画素 = bytes(バッファ)
    RGB = bytearray(幅 * 高さ * 3)
    RGB[0::3] = BGRAの画素[2::4]
    RGB[1::3] = BGRAの画素[1::4]
    RGB[2::3] = BGRAの画素[0::4]
    return 画像(幅, 高さ, bytes(RGB))


def toPNGの塊(種類: bytes, 中身: bytes) -> bytes:
    検査値 = zlib.crc32(種類 + 中身) & 0xFFFFFFFF
    return struct.pack(">I", len(中身)) + 種類 + 中身 + struct.pack(">I", 検査値)


def writePNG(出力先: Path, 対象: 画像):
    """8 ビットの RGB の PNG を書く。長い辺が 1568 画素を超える画像は書かない。"""
    if max(対象.幅, 対象.高さ) > 1568:
        raise 場面の撮影Error(f"画像の長い辺が 1568 画素を超えている: {対象.幅} × {対象.高さ}")
    行の長さ = 対象.幅 * 3
    生の行 = b"".join(b"\x00" + 対象.RGB[行 * 行の長さ:(行 + 1) * 行の長さ] for 行 in range(対象.高さ))
    頭の情報 = struct.pack(">IIBBBBB", 対象.幅, 対象.高さ, 8, 2, 0, 0, 0)
    中身 = b"\x89PNG\r\n\x1a\n" + toPNGの塊(b"IHDR", 頭の情報) + toPNGの塊(b"IDAT", zlib.compress(生の行, 6)) + toPNGの塊(b"IEND", b"")
    出力先.write_bytes(中身)


# ---------------------------------------------------------------------------
# 利用者ごとの設定の退避と復元
# ---------------------------------------------------------------------------

設定の控えのフォルダー名 = "設定の控え"
設定の控えの一覧のファイル名 = "控えの一覧.json"


@dataclass(frozen=True)
class 退避したファイル:
    中身: bytes
    更新時刻ナノ秒: int


def 設定フォルダーのパス() -> Path:
    return Path(os.environ["APPDATA"]) / 設定フォルダーの名前


def 退避できるファイルか(パス: Path) -> bool:
    """排他ロックのファイルは、動いているほかのエディターが持つので触らない。"""
    return パス.is_file() and パス.suffix != ".lock"


def 設定を退避する(フォルダー: Path) -> dict[str, 退避したファイル]:
    退避したファイルMap = {}
    if not フォルダー.is_dir():
        return 退避したファイルMap
    for パス in フォルダー.iterdir():
        if 退避できるファイルか(パス):
            退避したファイルMap[パス.name] = 退避したファイル(パス.read_bytes(), パス.stat().st_mtime_ns)
    return 退避したファイルMap


def 設定を復元する(フォルダー: Path, 退避したファイルMap: dict[str, 退避したファイル]):
    """走らせる前に無かったファイルを消し、あったファイルを中身と更新時刻ごと戻す。"""
    フォルダー.mkdir(parents=True, exist_ok=True)
    for パス in list(フォルダー.iterdir()):
        if 退避できるファイルか(パス) and パス.name not in 退避したファイルMap:
            パス.unlink()
    for 名前, 控えのファイル in 退避したファイルMap.items():
        パス = フォルダー / 名前
        if not パス.is_file() or パス.read_bytes() != 控えのファイル.中身:
            パス.write_bytes(控えのファイル.中身)
        os.utime(パス, ns=(控えのファイル.更新時刻ナノ秒, 控えのファイル.更新時刻ナノ秒))


def 設定の控えを消す(控えのフォルダー: Path):
    """控えのフォルダーの直下のファイルだけを消し、空になったフォルダーを消す。入れ子のフォルダーには触らない。"""
    if not 控えのフォルダー.is_dir():
        return
    for パス in 控えのフォルダー.iterdir():
        if パス.is_file():
            パス.unlink()
    with contextlib.suppress(OSError):
        控えのフォルダー.rmdir()


def write設定の控え(控えのフォルダー: Path, 退避したファイルMap: dict[str, 退避したファイル]):
    """控えのファイルを全部書いてから、最後に一覧を書く。一覧がある控えだけが、全部そろった控えである。"""
    設定の控えを消す(控えのフォルダー)
    控えのフォルダー.mkdir(parents=True)
    更新時刻Map = {}
    for 名前, 控えのファイル in 退避したファイルMap.items():
        (控えのフォルダー / 名前).write_bytes(控えのファイル.中身)
        更新時刻Map[名前] = 控えのファイル.更新時刻ナノ秒
    書きかけの一覧 = 控えのフォルダー / (設定の控えの一覧のファイル名 + ".書きかけ")
    書きかけの一覧.write_text(json.dumps(更新時刻Map, ensure_ascii=False, indent=2), encoding="utf-8")
    os.replace(書きかけの一覧, 控えのフォルダー / 設定の控えの一覧のファイル名)


def read設定の控え(控えのフォルダー: Path) -> dict[str, 退避したファイル] | None:
    """全部そろった控えを読む。一覧が無い控え(書いている途中で止まった控え)なら None を返す。"""
    一覧のパス = 控えのフォルダー / 設定の控えの一覧のファイル名
    if not 一覧のパス.is_file():
        return None
    更新時刻Map = json.loads(一覧のパス.read_text(encoding="utf-8"))
    退避したファイルMap = {}
    for 名前, 更新時刻ナノ秒 in 更新時刻Map.items():
        控えのパス = 控えのフォルダー / 名前
        if not 控えのパス.is_file():
            raise 場面の撮影Error(f"設定の控えの一覧にあるファイル {名前} が控えのフォルダーに無い。控えは消さずに残す: {控えのフォルダー}")
        退避したファイルMap[名前] = 退避したファイル(控えのパス.read_bytes(), 更新時刻ナノ秒)
    return 退避したファイルMap


def 前の走行の設定の控えを戻す(控えのフォルダー: Path, 設定フォルダー: Path):
    """前の走行が復元できずに終わっていれば(強制終了など)、何よりも先に控えから設定を戻す。"""
    if not 控えのフォルダー.is_dir():
        return
    前の控え = read設定の控え(控えのフォルダー)
    if 前の控え is None:
        設定の控えを消す(控えのフォルダー)
        return
    print("前の走行の設定の控えが残っていたので、先に設定を戻す", file=sys.stderr)
    設定を復元する(設定フォルダー, 前の控え)
    設定の控えを消す(控えのフォルダー)


@contextlib.contextmanager
def 設定を初めての起動の状態にして使う(控えのフォルダー: Path):
    """設定フォルダーを退避して控えをディスクへ書き、パネルの並べ方などを退けて、使い終えたら必ず元へ戻して控えを消す。"""
    フォルダー = 設定フォルダーのパス()
    前の走行の設定の控えを戻す(控えのフォルダー, フォルダー)
    退避したファイルMap = 設定を退避する(フォルダー)
    write設定の控え(控えのフォルダー, 退避したファイルMap)
    try:
        for 名前 in 初めての起動へ戻すために退ける設定のファイルList:
            (フォルダー / 名前).unlink(missing_ok=True)
        yield
    finally:
        設定を復元する(フォルダー, 退避したファイルMap)
        if 設定を退避する(フォルダー).keys() != 退避したファイルMap.keys():
            print("警告: 設定フォルダーのファイルの組が、走らせる前と違う", file=sys.stderr)
        設定の控えを消す(控えのフォルダー)


# ---------------------------------------------------------------------------
# 撮影用のプロジェクト
# ---------------------------------------------------------------------------

作業用のフォルダー名 = "作業用"
作業用のフォルダーの目印のファイル名 = "このスクリプトが作った作業用のフォルダー.txt"


@dataclass(frozen=True)
class 撮影用のプロジェクト:
    フォルダー: Path


def 作業用のフォルダーのパス(書き出し先: Path) -> Path:
    return 書き出し先 / 作業用のフォルダー名


def 作業用のフォルダーを消してよいか(書き出し先: Path) -> bool:
    """書き出し先の直下にあり、このスクリプトが目印のファイルを置いたフォルダーだけを、消してよい。"""
    作業用 = 作業用のフォルダーのパス(書き出し先)
    return 作業用.is_dir() and 作業用.resolve().parent == 書き出し先.resolve() and (作業用 / 作業用のフォルダーの目印のファイル名).is_file()


def 作業用のフォルダーを消す(書き出し先: Path):
    作業用 = 作業用のフォルダーのパス(書き出し先)
    if not 作業用.exists():
        return
    if not 作業用のフォルダーを消してよいか(書き出し先):
        raise 場面の撮影Error(f"{作業用} はこのスクリプトが作った作業用のフォルダーではないので、消さずに止まった。別の書き出し先を渡すか、そのフォルダーを動かしてほしい")
    shutil.rmtree(作業用, ignore_errors=True)


def 作業用のフォルダーへプロジェクトを作る(書き出し先: Path) -> 撮影用のプロジェクト:
    """作業用のフォルダーを作り直し、エディターがプロジェクトとして開ける目印のファイルだけを置いたフォルダーを入れる。"""
    作業用のフォルダーを消す(書き出し先)
    作業用 = 作業用のフォルダーのパス(書き出し先)
    フォルダー = 作業用 / "プロジェクト"
    フォルダー.mkdir(parents=True)
    (作業用 / 作業用のフォルダーの目印のファイル名).write_text("撮影スクリプトが作った。終わると消す。\n", encoding="utf-8")
    目印 = {
        "リリースバージョン": プロジェクトの目印のリリースバージョン,
        "開発バージョン": プロジェクトの目印の開発バージョン,
        "名前": "撮影用のプロジェクト",
        "識別子": uuid.uuid4().hex,
    }
    (フォルダー / "プロジェクト.blitzproject").write_text(json.dumps(目印, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return 撮影用のプロジェクト(フォルダー)


# ---------------------------------------------------------------------------
# 場面の実行
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class 実行中のエディター:
    プロセス: subprocess.Popen
    ハンドル: int
    プロジェクト: 撮影用のプロジェクト

    def to画面の位置(self, クライアント内の位置: 点) -> 点:
        原点 = readクライアント領域の原点(self.ハンドル)
        return 点(原点.x + クライアント内の位置.x, 原点.y + クライアント内の位置.y)


def エディターを起動する(実行ファイル: Path, プロジェクト: 撮影用のプロジェクト) -> 実行中のエディター:
    プロセス = subprocess.Popen([str(実行ファイル), "--project", str(プロジェクト.フォルダー)])
    try:
        ハンドル = findメインのウインドウ(プロセス.pid, 40.0)
        クライアント領域の寸法を揃える(ハンドル, *クライアント領域の寸法)
        前面にする(ハンドル)
    except BaseException:
        プロセス.kill()
        プロセス.wait()
        raise
    time.sleep(1.5)
    return 実行中のエディター(プロセス, ハンドル, プロジェクト)


def エディターを閉じる(エディター: 実行中のエディター):
    """閉じる要求を送り、終わらなければ(保存の確認が出たままなど)プロセスを止める。"""
    user32.PostMessageW(エディター.ハンドル, WM_CLOSE, 0, 0)
    try:
        エディター.プロセス.wait(timeout=6)
    except subprocess.TimeoutExpired:
        エディター.プロセス.kill()
        エディター.プロセス.wait()


def 画面でファイル名を入れて確定する操作を行う(エディター: 実行中のエディター, 画面の呼び名: str, ファイル名: str):
    ダイアログ = findダイアログ(エディター.プロセス.pid, 15.0)
    if ダイアログ is None:
        raise 場面の撮影Error(f"{画面の呼び名}が現れなかった")
    前面にする(ダイアログ)
    time.sleep(1.0)
    checkウインドウが前面か(ダイアログ)
    文字列を打つ(ファイル名)
    checkウインドウが前面か(ダイアログ)
    Enterを押す()
    締め切り = time.monotonic() + 10.0
    while findダイアログ(エディター.プロセス.pid, 0.0) is not None:
        if time.monotonic() > 締め切り:
            raise 場面の撮影Error(f"{画面の呼び名}が閉じなかった")
        time.sleep(0.2)
    time.sleep(1.0)


def 操作を行う(エディター: 実行中のエディター, 今の操作: 操作):
    checkエディターのウインドウが前面か(エディター)
    match 今の操作:
        case クリック(_, 位置):
            カーソルを動かす(エディター.to画面の位置(位置))
            左ボタンを押して離す()
        case ドラッグ(_, 始点, 終点):
            左ボタンを押したまま動かす(エディター.to画面の位置(始点), エディター.to画面の位置(終点))
        case ホイールを回す(_, 位置, ノッチ数):
            カーソルを動かす(エディター.to画面の位置(位置))
            ホイールのノッチを送る(ノッチ数)
        case カーソルを脇へ動かす():
            カーソルを動かす(エディター.to画面の位置(脇の位置))
        case 待つ(_, 秒):
            time.sleep(秒)
        case 欄に数を入れて確定する(_, 位置, 入れる文字):
            カーソルを動かす(エディター.to画面の位置(位置))
            左ボタンを押して離す()
            checkエディターのウインドウが前面か(エディター)
            全部を選ぶ()
            文字列を打つ(入れる文字)
            Enterを押す()
        case 画面でファイル名を入れて確定する(見出し, ファイル名):
            画面でファイル名を入れて確定する操作を行う(エディター, 見出し, ファイル名)
        case キーを押す(_, 仮想キー):
            キーを押して離す(仮想キー)


def 場面を撮る(エディター: 実行中のエディター, 今の場面: 場面, 書き出し先: Path):
    for 今の操作 in 今の場面.操作List:
        try:
            操作を行う(エディター, 今の操作)
        except 場面の撮影Error as 理由:
            raise 場面の撮影Error(f"場面 {今の場面.名前} の操作 {今の操作} で止まった: {理由}") from 理由
    time.sleep(今の場面.撮るまでの待ち秒)
    checkエディターのウインドウが前面か(エディター)
    原点 = readクライアント領域の原点(エディター.ハンドル)
    全体 = read画面の領域(原点.x, 原点.y, *クライアント領域の寸法)
    writePNG(書き出し先 / f"{今の場面.名前}_全体.png", 全体)
    writePNG(書き出し先 / f"{今の場面.名前}_パネル.png", 全体.範囲を切り出した画像(今の場面.パネルの矩形))
    print(f"撮った: {今の場面.名前}")


def 全部の場面を撮る(実行ファイル: Path, 書き出し先: Path) -> int:
    書き出し先.mkdir(parents=True, exist_ok=True)
    try:
        プロジェクト = 作業用のフォルダーへプロジェクトを作る(書き出し先)
        try:
            with 設定を初めての起動の状態にして使う(書き出し先 / 設定の控えのフォルダー名):
                全部の場面を撮って閉じる(実行ファイル, プロジェクト, 書き出し先)
        finally:
            作業用のフォルダーを消す(書き出し先)
        return 0
    except 場面の撮影Error as 理由:
        print(f"止まった: {理由}", file=sys.stderr)
        return 1


def 全部の場面を撮って閉じる(実行ファイル: Path, プロジェクト: 撮影用のプロジェクト, 書き出し先: Path):
    """エディターは終了のときに設定を書くので、設定を元へ戻す前に閉じ終える。"""
    エディター = エディターを起動する(実行ファイル, プロジェクト)
    try:
        for 今の場面 in 場面List:
            場面を撮る(エディター, 今の場面, 書き出し先)
    finally:
        エディターを閉じる(エディター)


def main(引数List: list[str]) -> int:
    if len(引数List) != 2:
        print("使い方: python scripts/パネルの場面を撮る.py <エディターの実行ファイル> <書き出し先のフォルダー>", file=sys.stderr)
        return 2
    Win32の関数の型を宣言する()
    user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
    return 全部の場面を撮る(Path(引数List[0]).resolve(), Path(引数List[1]).resolve())


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
