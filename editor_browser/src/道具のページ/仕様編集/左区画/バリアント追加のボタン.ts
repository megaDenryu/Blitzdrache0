import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'

// バリアント追加のボタンとは、選んでいるシートへバリアントを1つ足すボタンのことである。
export class バリアント追加のボタン extends 押せるボタン {
    constructor(状態: 仕様編集のページの状態, 操作: 仕様編集の操作係) {
        super('+ バリアント追加')
        this.onClick(() => {
            const シート = 状態.選んでいるシート()
            if (シート !== undefined) 操作.定義.バリアントを追加する(シート.id)
        })
    }
}
