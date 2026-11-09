import { DivC } from 'sengen-ui'
import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import type { 欄の指定 } from './欄の指定.ts'
import { 下書き状態欄 } from './下書き状態欄.ts'
import { 選択の入力欄 } from './選択の入力欄.ts'
import { 文字の欄のクラス } from './style.css.ts'

// 選択の欄とは、選択の入力欄と、その下書き状態欄を1組にした部品のことである。真偽・列挙・値オブジェクトの列挙のセルが使う。
export class 選択の欄 extends DivC {
    private readonly 入力欄: 選択の入力欄
    private readonly 下書き状態欄: 下書き状態欄

    constructor(状態: 仕様編集のページの状態, 選択肢List: readonly string[]) {
        super({ class: 文字の欄のクラス })
        this.入力欄 = new 選択の入力欄(状態, 選択肢List)
        this.下書き状態欄 = new 下書き状態欄(状態)
        this.childs([this.入力欄, this.下書き状態欄])
    }

    映す(欄: 欄の指定, ファイル: 仕様データの素データ): void {
        this.入力欄.映す(欄, ファイル)
        this.下書き状態欄.映す(欄)
    }
}
