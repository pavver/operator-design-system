//! Live examples for tab-panels.

use crate::kit::Example;
use leptos::prelude::*;
use operator_ui::prelude::*;

pub fn tab_panels() -> AnyView {
    let selected = RwSignal::new(0usize);
    let crossfade = RwSignal::new(0usize);

    view! {
        <Example title="Animated Tab Panels" note="TabPanels driven by an existing Tabs component selection signal." block=true>
            <div style="display: flex; flex-direction: column; width: 100%; gap: calc(var(--op-du) * 3);">
                <Tabs
                    variant=TabsVariant::Folder
                    items=vec![
                        TabItem::new("Overview"),
                        TabItem::new("Metrics").count(4),
                        TabItem::new("Logs"),
                    ]
                    selected=selected
                />
                <TabPanels value=selected padding=3.0>
                    <TabPanel index=0>
                        <div style="padding: calc(var(--op-du) * 4); background: var(--op-surface-alt); border: var(--op-dim-border) solid var(--op-border);">
                            <span style="font-weight: 700;">"Overview Panel"</span>
                            <p style="color: var(--op-text-secondary); margin-top: calc(var(--op-du) * 2);">
                                "System running smoothly. All services operational."
                            </p>
                        </div>
                    </TabPanel>
                    <TabPanel index=1>
                        <div style="padding: calc(var(--op-du) * 4); background: var(--op-surface-alt); border: var(--op-dim-border) solid var(--op-border);">
                            <span style="font-weight: 700;">"Metrics Panel"</span>
                            <p style="color: var(--op-text-secondary); margin-top: calc(var(--op-du) * 2);">
                                "CPU: 14% · Memory: 2.1 GB / 8 GB · Network: 420 KB/s."
                            </p>
                        </div>
                    </TabPanel>
                    <TabPanel index=2>
                        <div style="padding: calc(var(--op-du) * 4); background: var(--op-surface-alt); border: var(--op-dim-border) solid var(--op-border);">
                            <span style="font-weight: 700;">"Logs Panel"</span>
                            <p style="color: var(--op-text-secondary); margin-top: calc(var(--op-du) * 2);">
                                "[01:34:22] Cluster synchronized with leader node."
                            </p>
                        </div>
                    </TabPanel>
                </TabPanels>
            </div>
        </Example>
        <Example title="Crossfade" note="With an exit, the previous panel fades out in the same place while the next one enters." block=true>
            <div style="display: flex; flex-direction: column; width: 100%; gap: calc(var(--op-du) * 3);">
                <Tabs items=vec![TabItem::new("Job"), TabItem::new("Probe"), TabItem::new("Console")] selected=crossfade/>
                <TabPanels value=crossfade padding=3.0 enter=Transition::fade(motion::PANEL_SWITCH_MS) exit=Transition::fade(motion::PANEL_SWITCH_MS)>
                    <TabPanel index=0>
                        <div style="padding: calc(var(--op-du) * 4); background: var(--op-surface-alt); border: var(--op-dim-border) solid var(--op-border);">
                            <span style="font-weight: 700;">"Job"</span>
                            <p style="color: var(--op-text-secondary); margin-top: calc(var(--op-du) * 2);">"bracket.nc · 12 480 lines · 34 min left"</p>
                        </div>
                    </TabPanel>
                    <TabPanel index=1>
                        <div style="padding: calc(var(--op-du) * 4); background: var(--op-surface-alt); border: var(--op-dim-border) solid var(--op-border);">
                            <span style="font-weight: 700;">"Probe"</span>
                            <p style="color: var(--op-text-secondary); margin-top: calc(var(--op-du) * 2);">"Z probe: plate 20.00 mm, last touch −1.284 mm"</p>
                        </div>
                    </TabPanel>
                    <TabPanel index=2>
                        <div style="padding: calc(var(--op-du) * 4); background: var(--op-surface-alt); border: var(--op-dim-border) solid var(--op-border);">
                            <span style="font-weight: 700;">"Console"</span>
                            <p style="color: var(--op-text-secondary); margin-top: calc(var(--op-du) * 2);">"ok · ok · <Idle|MPos:0.000,0.000,0.000>"</p>
                        </div>
                    </TabPanel>
                </TabPanels>
            </div>
        </Example>
    }
    .into_any()
}
