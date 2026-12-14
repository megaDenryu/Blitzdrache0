import { DivC } from 'sengen-ui'
import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import type { 欄の指定 } from './欄の指定.ts'
import { 下書き状態欄 } from './下書き状態欄.ts'
import { 文字の入力欄 } from './文字の入力欄.ts'
import { 文字の欄のクラス } from './style.css.ts'

// 文字の欄とは、文字の入力欄と、その下書き状態欄を1組にした部品のことである。シートの名前・共用体名・説明・文字列のセルが使う。
// どの欄を指すかは映すたびに受け取る(変更先は、選んでいるシートや行の位置で変わるため)。
export class 文字の欄 extends DivC {
    private readonly 入力欄: 文字の入力欄
    private readonly 下書き状態欄: 下書き状態欄

    constructor(状態: 仕様編集のページの状態, 補助の文 = '') {
        super({ class: 文字の欄のクラス })
        this.入力欄 = new 文字の入力欄(状態, 補助の文)
        this.下書き状態欄 = new 下書き状態欄(状態)
        this.childs([this.入力欄, this.下書き状態欄])
    }

    映す(欄: 欄の指定, ファイル: 仕様データの素データ): void {
        this.入力欄.映す(欄, ファイル)
        this.下書き状態欄.映す(欄)
    }

    落とされた値を確定する(文: string): void {
        this.入力欄.落とされた値を確定する(文)
    }
}
