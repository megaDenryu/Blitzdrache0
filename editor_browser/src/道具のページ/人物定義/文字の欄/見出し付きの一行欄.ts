import { div, DivC } from 'sengen-ui'
import type { 文字の欄の変更先 } from '../操作/index.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 下書き状態欄 } from './下書き状態欄.ts'
import { 一行の入力欄 } from './一行の入力欄.ts'
import { 欄の見出しのクラス, 見出し付きの欄のクラス } from './style.css.ts'

// 見出し付きの一行欄とは、見出しの文と、一行の入力欄と、下書き状態欄を縦に組んだ、文字の欄1つの部品のことである。
export class 見出し付きの一行欄 extends DivC {
    private readonly 入力欄: 一行の入力欄
    private readonly 状態欄: 下書き状態欄

    constructor(状態: 人物定義のページの状態, 見出し: string, 補助の文: string) {
        super({ class: 見出し付きの欄のクラス })
        this.入力欄 = new 一行の入力欄(状態, 補助の文)
        this.状態欄 = new 下書き状態欄(状態)
        this.childs([div({ class: 欄の見出しのクラス, text: 見出し }), this.入力欄, this.状態欄])
    }

    映す(変更先: 文字の欄の変更先): void {
        this.入力欄.映す(変更先)
        this.状態欄.映す(変更先)
    }

    // 入力位置を欄へ置く。置けたか。
    入力位置を置く(): boolean {
        return this.入力欄.入力位置を置く()
    }
}
