//! The task list (Ctrl+W): its columns, the sort mark and the hint.

use crate::test_harness::Harness;

#[test]
fn the_task_list_shows_the_processor_column_and_its_order() {
    let mut h = Harness::builder().size(150, 40).build();
    h.reread().keys("@task_list");
    h.assert_screen("PID ▲");
    h.assert_screen("CPU %");
    h.assert_screen("[r] Restart process");
    h.assert_screen("[h] Kernel threads");
    h.keys("s");
    h.assert_screen("CPU % ▼");
    h.keys("h");
    h.assert_screen("[h] Hide kernel threads");
}
