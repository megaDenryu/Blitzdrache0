import { div, DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 物語帳の表示用の素データ } from '../../../生成/物語編集.ts'
import type { 物語編集のページの状態 } from '../ページの状態/index.ts'
import { 章項目の列 } from './章項目の列.ts'
import { 章の一覧のクラス, 章の一覧の見出しのクラス } from './style.css.ts'

// 章の一覧とは、広い画面の左に置く、章を縦に並べて選ぶ区画のことである。章を足す操作を見出しの下に置く。
export class 章の一覧 extends DivC {
    private readonly 並び: 章項目の列

    constructor(private readonly 状態: 物語編集のページの状態) {
        super({ class: 章の一覧のクラス })
        this.並び = new 章項目の列(状態)
        this.childs([
            div({ class: 章の一覧の見出しのクラス, text: '章の一覧' }),
            new 押せるボタン('章を足す').onClick(() => 状態.操作を渡す({ 種類: '章を足す' })),
            this.並び,
        ])
    }

    映す(帳: 物語帳の表示用の素データ): void {
        this.並び.映す(帳.章list, this.状態.選んでいる章()?.識別子)
    }
}
