import { DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 物語帳の表示用の素データ } from '../../../生成/物語編集.ts'
import type { 物語編集のページの状態 } from '../ページの状態/index.ts'
import { 章の選択欄 } from './章の選択欄.ts'
import { 章の選択帯のクラス } from './style.css.ts'

// 章の選択帯とは、狭い画面で、章を選ぶ選択欄と、章を足す操作を1行に並べた帯のことである。
export class 章の選択帯 extends DivC {
    private readonly 選択欄: 章の選択欄

    constructor(private readonly 状態: 物語編集のページの状態) {
        super({ class: 章の選択帯のクラス })
        this.選択欄 = new 章の選択欄(状態)
        this.childs([this.選択欄, new 押せるボタン('章を足す').onClick(() => 状態.操作を渡す({ 種類: '章を足す' }))])
    }

    映す(帳: 物語帳の表示用の素データ): void {
        this.選択欄.映す(帳.章list, this.状態.選んでいる章()?.識別子)
    }
}
