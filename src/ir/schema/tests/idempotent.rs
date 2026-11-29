use super::*;

#[test]
fn create_is_idempotent_and_makes_every_table() {
    let conn = fresh();
    create(&conn).unwrap();
    let mut q = Query::select();
    q.column(Alias::new("name"))
        .from(Alias::new("sqlite_master"))
        .and_where(Expr::col(Alias::new("type")).eq("table"));
    let names = db::fetch(&conn, &q, |row| row.get::<_, String>(0)).unwrap();
    for table in [
        "ir_snapshot",
        "ir_symbol",
        "ir_type",
        "ir_type_arg",
        "ir_signature",
        "ir_param",
        "ir_throws",
        "ir_type_param",
        "ir_type_param_bound",
        "ir_modifier",
        "ir_relation",
        "ir_attribute",
        "ir_unresolved",
    ] {
        assert!(names.iter().any(|n| n == table), "missing {table}");
    }
}
