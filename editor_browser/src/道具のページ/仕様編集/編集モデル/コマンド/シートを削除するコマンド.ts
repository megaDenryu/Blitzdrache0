import type { 仕様ファイル } from '../仕様ファイル.ts'
import type { Iファイルコマンド } from './ファイルコマンド.ts'

// 識別子に当たる仕様シートを削除するコマンド。最後の1枚は消さない。
export class シートを削除するコマンド implements Iファイルコマンド {
    constructor(readonly シート識別子: string) {}

    適用する(ファイル: 仕様ファイル): 仕様ファイル {
        if (ファイル.length <= 1) return ファイル
        return ファイル.filter(シート => シート.識別子 !== this.シート識別子)
    }
}
