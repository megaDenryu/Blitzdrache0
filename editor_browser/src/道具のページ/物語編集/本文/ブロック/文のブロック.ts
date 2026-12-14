import { DivC } from 'sengen-ui'
import type { ブロックの中身の表示用の素データ, 登場人物の表示用の素データ } from '../../../../生成/物語編集.ts'
import type { 文字の欄の変更先 } from '../../操作/index.ts'
import type { 物語編集のページの状態 } from '../../ページの状態/index.ts'
import { 下書き状態欄 } from '../../文字の欄/下書き状態欄.ts'
import type { 本文の操作係 } from '../本文の操作係.ts'
import { ブロックのツールバー } from './ブロックのツールバー.ts'
import { 文の入力欄 } from './文の入力欄.ts'
import { 話者の選択欄 } from './話者の選択欄.ts'
import { 文のブロックのクラス } from './style.css.ts'

// 文のブロックとは、地の文か台詞のブロック1つを、複数行の入力欄・下書き状態欄・ブロックのツールバーで組んだ部品のことである。台詞は上に話者の選択欄を持つ。
// 種類は作るときに決まる。種類が変わったブロックは、持ち主(ブロックの列)が作り直す。
export class 文のブロック extends DivC {
    private readonly 変更先: 文字の欄の変更先
    private readonly 入力欄: 文の入力欄
    private readonly 下書き状態欄: 下書き状態欄
    private readonly 話者: 話者の選択欄 | undefined

    constructor(ブロック: string, 台詞か: boolean, 状態: 物語編集のページの状態, 操作: 本文の操作係) {
        super({ class: 文のブロックのクラス })
        this.変更先 = { 種類: 'ブロックの文', ブロック }
        this.入力欄 = new 文の入力欄(ブロック, 状態, 操作)
        this.下書き状態欄 = new 下書き状態欄(状態)
        this.話者 = 台詞か ? new 話者の選択欄(ブロック, 状態, 操作) : undefined
        this.childs([this.話者, this.入力欄, this.下書き状態欄, new ブロックのツールバー(ブロック, 台詞か, 操作, this.入力欄)])
    }

    映す(中身: ブロックの中身の表示用の素データ, 登場人物List: readonly 登場人物の表示用の素データ[]): void {
        this.入力欄.映す(this.変更先)
        this.下書き状態欄.映す(this.変更先)
        if (中身.種類 === '台詞') this.話者?.映す(登場人物List, 中身.話者識別子)
    }

    入力位置を置く(位置: number): void {
        this.入力欄.入力位置を置く(位置)
    }
}
