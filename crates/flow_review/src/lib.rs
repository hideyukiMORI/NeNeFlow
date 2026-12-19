#![no_std]
#![forbid(unsafe_code)]

use flow_domain::ChangeSet;

/// 条件の改訂一覧に載せるかどうか。図形だけの変更は別欄に残す。
pub fn includes_condition_change(change: &ChangeSet) -> bool {
    match change {
        ChangeSet::Unchanged | ChangeSet::LayoutOnly => false,
        ChangeSet::ConditionOnly | ChangeSet::ConditionAndLayout => true,
    }
}

#[cfg(test)]
mod tests;
