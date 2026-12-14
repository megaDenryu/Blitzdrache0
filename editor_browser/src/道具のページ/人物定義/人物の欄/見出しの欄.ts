import { div, DivC } from 'sengen-ui'
import type { 文字の欄の変更先 } from '../操作/index.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 見出し付きの一行欄 } from '../文字の欄/見出し付きの一行欄.ts'
import { 見出し付きの複数行欄 } from '../文字の欄/見出し付きの複数行欄.ts'
import { 区画の枠のクラス } from '../共通/区画の枠.css.ts'
import { 区画の見出しのクラス } from './style.css.ts'

const 名前の変更先: 文字の欄の変更先 = { 種類: '名前' }
const 作者の変更先: 文字の欄の変更先 = { 種類: '作者' }

// 見出しの欄とは、人物の名前と作者を書く欄のことである。名前は空にできず、改行を含められない。作者は空にすると書かないことになる。
export class 見出しの欄 extends DivC {
    private readonly 名前の欄: 見出し付きの一行欄
    private readonly 作者の欄: 見出し付きの複数行欄

    constructor(状態: 人物定義のページの状態) {
        super({ class: 区画の枠のクラス })
        this.名前の欄 = new 見出し付きの一行欄(状態, '名前', 'ゲームで見せる名前(1行)')
        this.作者の欄 = new 見出し付きの複数行欄(状態, '作者', '省いてよい')
        this.childs([div({ class: 区画の見出しのクラス, text: '見出し' }), this.名前の欄, this.作者の欄])
    }

    映す(): void {
        this.名前の欄.映す(名前の変更先)
        this.作者の欄.映す(作者の変更先)
    }

    名前の欄へ入力位置を置く(): boolean {
        return this.名前の欄.入力位置を置く()
    }
}
