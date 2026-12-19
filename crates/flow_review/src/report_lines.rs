use crate::ReviewReport;
pub(crate) enum ReportLines<'a, 'b> {
    All(&'a ReviewReport<'b>),
    WithoutLayout(&'a ReviewReport<'b>),
}
