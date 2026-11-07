import { DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { シートの選択欄 } from './シートの選択欄.ts'
import { シートの選択帯のクラス } from './style.css.ts'

// シートの選択帯とは、狭い画面で、シートを選ぶ選択欄と、シートを足す操作を1行に並べた帯のことである。
export class シートの選択帯 extends DivC {
    private readonly 選択欄: シートの選択欄

    constructor(
        private readonly 状態: 仕様編集のページの状態,
        操作: 仕様編集の操作係,
    ) {
        super({ class: シートの選択帯のクラス })
        this.選択欄 = new シートの選択欄(操作)
        this.childs([this.選択欄, new 押せるボタン('+ 追加').onClick(() => 操作.シートを追加する())])
    }

    映す(ファイル: 仕様データの素データ): void {
        this.選択欄.映す(ファイル, this.状態.選んでいるシート()?.id)
    }
}
