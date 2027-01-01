# What you can depend on

Every name, command, setting and problem code of spidder that an app, a
script or an editor can use. [STABILITY.md](../STABILITY.md) says what is
promised about them: none is taken away without a warning first.

An argument with `=` can be left out. This page is made from the source by
`python3 tools/public-names.py`; don't edit it by hand.

## Names from `spidder`

```text
a
abbr
address
after(seconds, action)
area
article
aside
audio
b
bdi
bdo
blockquote
br
button
canvas
caption
circle
cite
clip_path
clipboard()
code
col
colgroup
component(func)
data
dd
defs
del_
delete(url, then=, headers=, credentials=, retries=, optimistic=)
details
dfn
dialog
div
dl
download(url, name=, then=, headers=, credentials=, retries=)
dt
Element
ellipse
em
every(seconds, action)
fe_blend
fe_color_matrix
fe_composite
fe_displacement_map
fe_drop_shadow
fe_flood
fe_gaussian_blur
fe_merge
fe_merge_node
fe_morphology
fe_offset
fe_turbulence
fetch(url, headers=, credentials=, retries=, stream=)
fieldset
figcaption
figure
filter_
focus(id)
footer
foreign_object
form
g
h1
h2
h3
h4
h5
h6
header
hgroup
hr
i
iframe
image
img
input
ins
js(module, *, name=)
kbd
label
legend
li
line
linear_gradient
location()
main
map_
mark
marker
mask
menu
merge_classes(ours, yours=)
meter
nav
navigate(to, replace=, scroll=)
ol
on_cleanup(action)
on_mount(action)
optgroup
option
output
p
page_title(text)
patch(url, then=, headers=, credentials=, retries=, optimistic=, stream=)
path
pattern
picture
polygon
polyline
post(url, then=, headers=, credentials=, retries=, optimistic=, stream=)
pre
preview(file)
progress
put(url, then=, headers=, credentials=, retries=, optimistic=, stream=)
q
radial_gradient
read_text(file, encoding=)
rect
Router(routes, not_found=, error=)
rp
rt
ruby
s
samp
saved_state(name, initial)
search
section
select
set_theme(choice)
small
source
span
state(initial)
stop
strong
sub
summary
sup
svg
symbol
table
tbody
td
text
text_path
textarea
tfoot
th
thead
theme()
theme_choice()
time
title
tr
track
tspan
u
ul
unique_id(prefix=)
use
var
video
wbr
```

## Names from `spidder.ui`

```text
ACCENT_RING
Accordion(items, multiple=, default_open=, level=, variant=, className=)
Alert(title, *content, children=, tone=, on_close=, className=)
AreaChart(rows, x, y, prefix=, suffix=, decimals=, label=, height=, empty=, className=)
AsyncView(loading, error=, *content, children=, label=, on_retry=, className=)
AudioPlayer(src, title=, subtitle=, autoplay=, on_ended=, className=)
Avatar(name, size=, className=)
AVATAR_TONES
Badge(label, tone=, dot=, className=)
BarChart(rows, x, y, names=, stacked=, horizontal=, sort=, prefix=, suffix=, decimals=, label=, height=, empty=, className=, picked=, on_pick=, title=)
BOX_OFF
BOX_ON
Button(label, on_click=, variant=, size=, disabled=, type=, icon=, loading=, end_icon=, className=, expanded=, popup=, id=)
Card(title=, *content, children=, description=, icon=, highlight=, className=)
ChartCell(column, row, className=)
Checkbox(checked, on_change, label, description=, disabled=, className=)
Combobox(options, value, on_change, label=, placeholder=, empty=, variant=, className=)
DataChart(url, x, y=, by=, label=, horizontal=, most=, prefix=, suffix=, decimals=, link=, height=, empty=, headers=, className=)
DataTable(url, columns=, label=, empty=, striped=, cell=, search=, download=, page_size=, headers=, link=, hide_columns=, pick=, actions=, on_pick=, on_act=, className=)
DatePicker(value, on_change, label=, placeholder=, min=, max=, monday_first=, variant=, className=)
Dialog(title, on_close, *content, children=, description=, size=, icon=, tone=, className=)
Donut(rows, name, value, center=, caption=, prefix=, suffix=, decimals=, label=, empty=, className=)
Drawer(title, on_close, *content, children=, description=, side=, size=, variant=, className=)
DrawerFooter(*content, children=, className=)
file_extension(file)
file_is_image(file)
file_problem(file, accept, max_size)
file_size_label(size)
file_turned_away(chosen, accept, max_size)
FilePicker(file, on_change, label=, accept=, hint=, max_size=, uploading=, progress=, error=, disabled=, className=)
files_added(files, chosen, accept, max_size, max_files)
files_fresh(files, chosen, accept, max_size)
files_skipped(files, chosen, accept, max_size, max_files)
files_total_label(files)
FileThumbnail(file, size=, className=)
FunnelChart(rows, name, value, prefix=, suffix=, decimals=, label=, empty=, className=)
GoalBars(rows, name, value, goal, prefix=, suffix=, decimals=, label=, empty=, className=)
Heatmap(rows, value, date=, x=, y=, prefix=, suffix=, decimals=, label=, empty=, className=)
Histogram(rows, value, step, start=, items=, prefix=, suffix=, decimals=, label=, height=, empty=, className=)
Icon(name, size=, className=)
ICONS
Image(src, alt, width=, height=, srcset=, sizes=, ratio=, fit=, lazy=, caption=, fallback=, className=)
LineChart(rows, x, y, names=, zero=, prefix=, suffix=, decimals=, label=, height=, empty=, className=)
Menu(label, items, on_select, align=, variant=, icon=, className=)
MultiFilePicker(files, on_change, label=, accept=, hint=, max_size=, max_files=, view=, uploading=, progress=, error=, disabled=, className=)
Page(title, *content, children=, lang=, embedded=, className=)
Pagination(page, pages, on_change, variant=, siblings=, label=, className=)
Progress(value, label=, tone=, className=)
RadioGroup(options, value, on_change, label=, variant=, columns=, disabled=, className=)
ScatterChart(rows, x, y, name=, group=, x_prefix=, x_suffix=, prefix=, suffix=, decimals=, label=, height=, empty=, className=)
SegmentedBar(rows, name, value, prefix=, suffix=, decimals=, label=, empty=, className=)
Select(value, options, on_change, label=, placeholder=, className=)
Skeleton(width=, height=, round=, className=)
Slider(value, on_input, label=, min=, max=, step=, suffix=, variant=, disabled=, className=)
Sparkline(values, label=, height=, className=)
Spinner(label=, size=, variant=, className=)
Stack(*content, children=, gap=, horizontal=, justify=, className=)
Stat(label, value, change=, since=, trend=, good=, className=)
SURFACE
Switch(checked, on_change, label=, description=, disabled=, className=)
TABLE
Table(columns, rows, empty=, striped=, cell=, className=, label=, page_size=)
TABLE_BODY
TABLE_HEAD
TABLE_ROW
TABLE_STRIPE
TableCell(column, row, className=)
Tabs(tabs, selected, on_select, *content, variant=, className=, children=)
Textarea(value, on_input, label=, placeholder=, hint=, error=, rows=, max_length=, autogrow=, variant=, disabled=, className=)
TextField(value, on_input, label=, placeholder=, type=, hint=, error=, icon=, id=, autocomplete=, on_blur=, className=)
ThemeToggle(className=)
Toast(message, on_close, seconds=, tone=, title=, className=)
Tooltip(text, *content, children=, side=, shortcut=, variant=, className=)
VideoPlayer(src, poster=, title=, captions=, captions_label=, captions_lang=, chapters=, on_ended=, className=)
VirtualList(items, row=, row_height=, height=, id_field=, label=, empty=, overscan=, className=)
Waterfall(rows, name, value, start, start_label=, end_label=, prefix=, suffix=, decimals=, label=, height=, empty=, className=)
```

## Names from `spidder.testing`

```text
Calls
calls()
Calls.calls
check(element, on=)
choose(element, option)
click(element)
Element
Element.attr(name)
Element.checked
Element.classes
Element.current_time
Element.disabled
Element.duration
Element.find(*, text=, role=, name=, label=, css=)
Element.find_all(*, text=, role=, name=, label=, css=)
Element.focused
Element.has(*, text=, role=, name=, label=, css=)
Element.muted
Element.paused
Element.playback_rate
Element.tag
Element.text
Element.value
Element.visible
Element.volume
FetchMock
FetchMock.requests
FetchRequest
FetchRequest.files
FetchRequest.form
FetchRequest.headers
FetchRequest.json
FetchRequest.method
FetchRequest.text
FetchRequest.url
fill(element, text)
fire(element, event, *, current_time=, duration=, volume=, muted=, playback_rate=, width=, height=)
mock_fetch(url, *, json=, text=, status=, method=, delay=, pieces=, every=, cut_off=)
pick(element, *names, type=)
press(element, key)
render(view, *, url=, theme=)
Screen
Screen.copied
Screen.title
Screen.url
scroll(element, top)
submit(element)
wait(seconds)
```

## Names from `spidder.server`

```text
table_chart(data, params, *, columns, max_size=)
table_csv(data, params, *, columns, max_rows=)
table_keys(data, params, *, columns, max_rows=)
table_page(data, params, *, columns, size=, max_size=, totals=)
table_route(app, path, data, *, columns, size=, max_size=, totals=, download=, pick_all=, **options)
TableError
```

## Commands

```text
spidder new
spidder dev
spidder dev --port
spidder dev --component
spidder dev --api
spidder dev --allow-host
spidder build
spidder build --out-dir
spidder build --component
spidder build --no-css
spidder build --base
spidder build --host
spidder build --source-map
spidder build --split
spidder build --prerender
spidder build --no-prerender
spidder build --precompress
spidder build --no-inline
spidder preview
spidder preview --port
spidder preview --out-dir
spidder preview --base
spidder preview --allow-host
spidder deploy
spidder deploy --host
spidder deploy --dry-run
spidder deploy --remote
spidder deploy --branch
spidder deploy --project
spidder deploy --domain
spidder explain
spidder explain --json
spidder check
spidder check --json
spidder lsp
spidder test
spidder test -k
spidder test --open
spidder test --json
spidder test --browser
spidder api
spidder api --out
spidder api --check
spidder docs
spidder agents
spidder <app.py>
spidder <app.py> --out-dir
spidder <app.py> --release
spidder runtime
spidder runtime --out-dir
spidder runtime --release
spidder --version
```

## Settings under `[tool.spidder]`

```text
accent
api
api-path
base
description
domain
editor
entry
host
inline
inspect
paths
precompress
prerender
project
split
theme
title
```

## Environment variables

```text
SPIDDER_BROWSER
SPIDDER_CACHE_DIR
SPIDDER_EDITOR
SPIDDER_TAILWIND
```

## Codes of errors

```text
action-in-body
autoplay-and-paused
block-returns
block-sets-nothing
builder-arity
builder-as-value
builder-call
builder-default
builder-expected
call-arguments
call-keyword
callback-arity
callback-as-value
callback-default
callback-expected
callback-expected-in-test
change-gives-none
change-outside
children-as-value
children-default
class-use
classes-not-called
classes-not-one-string
classes-twice
clipboard-binding
component-brackets
component-in-value
component-not-function
component-row-root
comprehension-shape
computed-redefined
computed-shadows-prop
computed-target
constant-changed
def-handler-params
def-handler-too-many-params
dict-attribute
download-arguments
download-binding
duplicate-component
duplicate-param
duplicate-prop
element-in-value
elements-in-value-prop
error-page-message
error-page-props
fetch-arguments
fetch-binding
fetch-optimistic
fetch-then
file-input-value
focus-arity
focus-place
format-spec
function-argument
handler-called
handler-only-call
handler-params
handler-too-many-params
held-call-arguments
helper-arguments
helper-as-action
helper-as-value
helper-statement
js-browser-object
js-callback-hint
js-decorator
js-file
js-package
js-result-unknown
key-outside-list
key-reads-state
library-call
library-module-call
library-value
lifecycle-arguments
lifecycle-not-in-body
location-binding
location-place
media-prop-on-element
missing-prop
missing-return
mixed-concat
modal-attr
module-import
mutation
mutation-in-test
name-taken
navigate-arity
navigate-keyword
no-component
no-such-component
not-a-callback
not-found-props
object-change
optimistic-expected
own-changes-state
package-in-browser
page-title-arguments
page-title-not-in-body
partial
prop-kind
prop-shadowed
read-text-arguments
read-text-binding
record-class
request-credentials
request-keyword
request-misplaced
request-retries
request-stream
reserved-component-name
reserved-name
reserved-prop
rest-by-name
route-clash
route-missing-prop
route-page
route-page-called
route-page-unknown
route-param-kind
route-param-not-prop
route-pattern
route-segment
router-keyword
router-table
row-root
saved-state-args
saved-state-binding
saved-state-kind
saved-state-name
script-url
send-arguments
send-binding
server-in-browser
set-on-some-paths
set-plus
setter-needs-value
shared-outside-component
shared-set-outside-component
sorted-args
spread-children
state-arity
state-binding
state-changed-in-place
state-made-local
state-set-in-body
stream-progress
syntax
test-function
test-waits-inside
testing-arguments
testing-outside-test
testing-outside-test-file
theme-at-top
then-expected
title-for-tab
too-many-args
top-level-assign
top-level-statement
unique-id-args
unique-id-place
unique-id-target
unknown-attribute
unknown-element
unknown-error
unknown-event
unknown-name
unknown-prop
unknown-setter
unknown-testing-name
unreachable-statement
unresolved-import
unsupported-call
unsupported-change
unsupported-expr
unsupported-handler
unsupported-index
unsupported-library-name
unsupported-method
unsupported-param
unsupported-statement
use-value
used-before-defined
value-event-on-element
void-children
```

## Codes of warnings

```text
assembled-class-name
autoplay-with-sound
deprecated
missing-alt
prop-not-text
read-after-set
unknown-class
unknown-field
unknown-style
wrong-start
```

## In a release bundle, for JavaScript

```text
effect
mount
signal
```
