//! Live examples for data table.

use crate::kit::{Example, backend, instant};
use leptos::prelude::*;
use operator_ui::prelude::*;

fn camera_rows() -> Vec<TableRow> {
    [
        ("c1", "Gate North", "Online", "12", "H.265", "4K"),
        ("c2", "Gate South", "Online", "18", "H.265", "1080p"),
        ("c3", "Yard East", "Offline", "—", "H.264", "1080p"),
        ("c4", "Parking A", "Online", "40", "H.264", "720p"),
        ("c5", "Warehouse dock", "Alarm", "9", "H.265", "4K"),
        ("c6", "Server room", "Online", "3", "MJPEG", "720p"),
        ("c7", "Reception", "Online", "22", "H.265", "1080p"),
        ("c8", "Roof", "Offline", "—", "H.264", "4K"),
    ]
    .into_iter()
    .map(|(id, a, b, c, d, e)| TableRow::new(id, [a, b, c, d, e]))
    .collect()
}

pub fn data_table() -> AnyView {
    let b = backend();
    let rows = RwSignal::new(camera_rows());
    let selected = RwSignal::new(Some("c5".to_string()));
    let loading = RwSignal::new(false);
    let columns = || {
        vec![
            Column::new("Camera").sortable(),
            Column::new("Status").sortable().width(24.0),
            Column::new("RTT, ms").numeric().sortable().width(22.0),
            Column::new("Codec").width(20.0),
            Column::new("Resolution").width(24.0),
        ]
    };
    let no_rows: Vec<TableRow> = Vec::new();
    let reload = AsyncAction::new(move |()| async move {
        loading.set(true);
        let r = b.call("reload cameras".into()).await;
        loading.set(false);
        r
    });
    view! {
        <Example title="Sortable, selectable" note="Click a header to sort ascending, descending, then back to the original order." block=true>
            <DataTable
                columns=columns()
                rows=rows
                selected=selected
                loading=loading
                max_height=70.0
                label="Cameras"
                on_row_click=Callback::new(move |id: String| b.log(format!("[UI] row {id}")))
            />
            <div class="demo-inline">
                <ActionButton text="Reload" icon=icons::REFRESH on_click=reload/>
                <ActionButton text="Clear rows" on_click=instant(move || rows.set(Vec::new()))/>
                <ActionButton text="Restore rows" on_click=instant(move || rows.set(camera_rows()))/>
            </div>
        </Example>
        <Example title="Dense, empty" block=true>
            <DataTable
                columns=columns()
                rows=no_rows
                dense=true
                empty=ViewFn::from(|| view! { <EmptyState title="No cameras" description="Add a camera to see it here." compact=true/> })
            />
        </Example>

        <Example title="Customization" note="Scoped header and body cells, custom metrics and application sort strings." block=true>
            <ThemeRoot strings=Callback::new(|key| match key {
                "data-table.sort-ascending" => Some("Order from A to Z".to_string()),
                "data-table.sort-descending" => Some("Order from Z to A".to_string()),
                "data-table.sort-clear" => Some("Restore source order".to_string()),
                _ => None,
            })>
                <DataTable columns=vec![Column::new("Camera").sortable()] rows=vec![TableRow::new("gate", ["Gate North"])]
                    row_height=13.0 padding_x=5.0 header_height=10.0
                    sort_gap=1.5 sort_padding=1.5 icon_size=5.0 font_size=16.0 line_height=20.0 header_font_size=15.0 header_letter_spacing=1.0
                    header=|| view! { <span class="op-t-caption">"Header slot"</span> }
                    before_options=|| view! { <span class="op-t-caption demo-muted">"Before rows"</span> }
                    after_options=|| view! { <span class="op-t-caption demo-muted">"After rows"</span> }
                    cell=Callback::new(|data: TableCell| view! { <strong>{data.value}</strong> }.into_any())
                    header_cell=Callback::new(|data: TableHeaderCell| view! { <span>{data.column.title}</span> }.into_any())
                    footer=|| view! { <span class="op-t-caption">"Application footer"</span> }
                />
            </ThemeRoot>
        </Example>
        <Example title="Dense, loading, empty and row slot" note="Dense row height, loading bar thickness, empty padding, and a scoped row slot." block=true>
            <div class="demo-stack">
                <DataTable columns=vec![Column::new("Tool"), Column::new("Diameter")] rows=vec![TableRow::new("t1", ["T1", "3.175 mm"]), TableRow::new("t2", ["T2", "1.0 mm"])]
                    dense=true dense_row_height=12.0 loading=true loading_thickness=1.0
                    row=Callback::new(|row: TableRow| view! { <div class="op-t-caption">{format!("Row slot: {}", row.id)}</div> }.into_any())/>
                <DataTable columns=vec![Column::new("Tool")] rows=vec![] empty_padding=9.0/>
            </div>
        </Example>
    }
    .into_any()
}
