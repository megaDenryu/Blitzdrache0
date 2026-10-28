import type { 通信の結果 } from '../../通信/index.ts'

export type 成功でない結果 = Exclude<通信の結果<unknown>, { 種類: '成功' }>

// 失敗の文とは、通信の失敗を、利用者へ知らせる1つの文にしたもののことである。
export function 失敗の文(操作: string, 結果: 成功でない結果): string {
    switch (結果.種類) {
        case '失敗':
            return `${操作}に失敗した(状態の番号 ${結果.状態の番号}): ${結果.理由}`
        case '届かなかった':
            return `${操作}の返事が届かなかった: ${結果.理由}`
    }
}
