import { シートを更新する, type 仕様ファイル } from '../仕様ファイル.ts'
import type { Iファイルコマンド } from './ファイルコマンド.ts'

// 最後の1つは消さない。
export class バリアントを削除するコマンド implements Iファイルコマンド {
    constructor(
        readonly シート識別子: string,
        readonly バリアント位置: number,
    ) {}

    適用する(ファイル: 仕様ファイル): 仕様ファイル {
        return シートを更新する(ファイル, this.シート識別子, シート => {
            if (シート.バリアント一覧.length <= 1) return シート
            return シート.バリアントを削除する(this.バリアント位置)
        })
    }
}
