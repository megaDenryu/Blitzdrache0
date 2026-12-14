import { div, DivC } from 'sengen-ui'
import type { 章の表示用の素データ } from '../../../生成/物語編集.ts'
import type { 文字の欄の変更先 } from '../操作/index.ts'
import type { 物語編集のページの状態 } from '../ページの状態/index.ts'
import { 下書き状態欄 } from '../文字の欄/下書き状態欄.ts'
import { 一行の入力欄 } from '../文字の欄/一行の入力欄.ts'
import { 意図メモの枠のクラス } from '../文字の欄/style.css.ts'
import { 複数行の入力欄 } from '../文字の欄/複数行の入力欄.ts'
import { 確認つきの章を消すボタン } from './確認つきの章を消すボタン.ts'
import { 欄の見出しのクラス, 章が選ばれていない属性, 章の設定のクラス, 章の設定の案内のクラス, 章の設定の内容のクラス } from './style.css.ts'

// 章の設定とは、選んでいる章の表題と意図メモを書き、その章を消す区画のことである。章を選んでいないときは、章を選ぶよう案内を出す。
// 表題と意図メモは文字の欄であり、確定(blur と change)で送る。入力欄は章が変わっても作り直さず、映すたびに今の章の変更先を渡す。
// 章を消すのは確認つきである。消した後に選び直す章は、ページの状態が決める。
export class 章の設定 extends DivC {
    private readonly 表題の欄: 一行の入力欄
    private readonly 表題の下書き状態欄: 下書き状態欄
    private readonly 意図メモの欄: 複数行の入力欄
    private readonly 意図メモの下書き状態欄: 下書き状態欄
    private readonly 消すボタン: 確認つきの章を消すボタン
    private 章の識別子: string | undefined

    constructor(状態: 物語編集のページの状態) {
        super({ class: 章の設定のクラス })
        this.表題の欄 = new 一行の入力欄(状態, '章の表題')
        this.表題の下書き状態欄 = new 下書き状態欄(状態)
        this.意図メモの欄 = new 複数行の入力欄(状態, '作者だけが読む意図メモ。本文には出ない', 意図メモの枠のクラス)
        this.意図メモの下書き状態欄 = new 下書き状態欄(状態)
        this.消すボタン = new 確認つきの章を消すボタン(() => {
            if (this.章の識別子 !== undefined) 状態.操作を渡す({ 種類: '章を消す', 章: this.章の識別子 })
        })
        this.childs([
            div({ class: 章の設定の案内のクラス, text: '章を選ぶと、表題と意図メモを書ける' }),
            div({ class: 章の設定の内容のクラス }).childs([
                div({ class: 欄の見出しのクラス, text: '表題' }),
                this.表題の欄,
                this.表題の下書き状態欄,
                div({ class: 欄の見出しのクラス, text: '意図メモ' }),
                this.意図メモの欄,
                this.意図メモの下書き状態欄,
                this.消すボタン,
            ]),
        ])
    }

    映す(章: 章の表示用の素データ | undefined): void {
        this.toggleAttribute(章が選ばれていない属性.attribute, 章 === undefined, 章が選ばれていない属性.value.選ばれていない)
        if (章?.識別子 !== this.章の識別子) {
            this.消すボタン.確認待ちを解く()
            this.章の識別子 = 章?.識別子
        }
        if (章 === undefined) return
        const 表題の変更先: 文字の欄の変更先 = { 種類: '章の表題', 章: 章.識別子 }
        const 意図メモの変更先: 文字の欄の変更先 = { 種類: '章の意図メモ', 章: 章.識別子 }
        this.表題の欄.映す(表題の変更先)
        this.表題の下書き状態欄.映す(表題の変更先)
        this.意図メモの欄.映す(意図メモの変更先)
        this.意図メモの下書き状態欄.映す(意図メモの変更先)
    }

    片付ける(): void {
        this.消すボタン.片付ける()
    }
}
