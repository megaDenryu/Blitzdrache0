import { DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { シートタブの並び } from './シートタブの並び.ts'
import { シートのタブ帯のクラス } from './style.css.ts'

// シートのタブ帯とは、広い画面で、シートのタブを横に並べ、右にシートを足す操作を置いた帯のことである。タブが多いときは横に流せる。
// シートが0枚のときは、足す操作だけが残る。
export class シートのタブ帯 extends DivC {
    private readonly タブの並び: シートタブの並び

    constructor(
        private readonly 状態: 仕様編集のページの状態,
        操作: 仕様編集の操作係,
    ) {
        super({ class: シートのタブ帯のクラス })
        this.タブの並び = new シートタブの並び(操作)
        this.childs([this.タブの並び, new 押せるボタン('+ シート追加').onClick(() => 操作.シートを追加する())])
    }

    映す(ファイル: 仕様データの素データ): void {
        this.タブの並び.映す(ファイル, this.状態.選んでいるシート()?.id)
    }
}
