# Form

## Overview

`Form` collects, validates and submits information on a data page. It consists of a `Form`
container plus several `FormItem`s: `Form` handles overall layout (label width / position / inline
arrangement), while `FormItem` renders one field's label, required asterisk and validation error,
and wraps an input widget (`Input`, `TextArea`, `Select`, `CheckBox`, `Switch`, etc.).

The framework has built-in rule-based validation: when a field **blurs (`@blur`)** or **changes
(`@change`)**, rules are evaluated and a red error message appears below the field. Imperative
`validate` / `resetFields` / `clearValidate` APIs are available for submit buttons.

## Code examples

### Basic usage

Put several `FormItem`s inside a `Form`; each declares a `label` and contains one input widget.
`label-width` sets the label area width for all items.

```qml
Form {
    width: 400px
    height: wrap_content
    label-width: 90px

    FormItem {
        label: "Name"
        prop: "name"
        required: true
        Input { width: match_parent height: 36px placeholder: "Enter name" }
    }
    FormItem {
        label: "Email"
        prop: "email"
        type: "email"
        Input { width: match_parent height: 36px placeholder: "Enter email" }
    }
}
```

### Validation rules

Declare rule attributes on `FormItem`; validation runs automatically on blur / change:

| Rule attribute | Description |
|----------------|-------------|
| `required` | Required; error on empty value (default message "Please fill in {label}") |
| `type` | Type check: `number` / `email` / `url` / `phone` / `date` |
| `pattern` | Regular expression check |
| `min` / `max` | Numeric comparison for `type: number` or numeric-convertible values, otherwise character length |
| `min-length` / `max-length` | Character length bounds |
| `message` | Custom error message (overrides the default text of any rule above) |

```qml
FormItem {
    label: "Age"
    prop: "age"
    type: "number"
    min: 0
    max: 150
    message: "Age must be between 0 and 150"
    Input { width: match_parent height: 36px }
}
```

### Label position and inline layout

`label-position` supports `left` / `right` / `top`; `inline: true` arranges form items horizontally.
Written on `Form`, these are forwarded to all `FormItem`s and may be overridden per item.

```qml
Form {
    width: match_parent
    label-width: 80px
    label-position: right
    inline: true

    FormItem { label: "User"     Input { width: 160px height: 32px } }
    FormItem { label: "Password" Input { width: 160px height: 32px } }
}
```

### Submit, reset and clear validation

Call the imperative APIs from a button callback (argument is the view's `ui_name`, typically
`&self.ui_name`):

```rust
#[callback]
async fn on_submit(&mut self) {
    let ok = huiyu_gui_core::common::global_api::validate_form_by_ui_name(&self.ui_name);
    info!("form validation result: {}", ok);
}

#[callback]
async fn on_reset(&mut self) {
    // Restore every field to its initial value and clear errors
    huiyu_gui_core::common::global_api::reset_form_fields_by_ui_name(&self.ui_name);
}

#[callback]
async fn on_clear(&mut self) {
    // Clear only error messages, keep field values
    huiyu_gui_core::common::global_api::clear_form_validate_by_ui_name(&self.ui_name);
}
```

## Form attributes

| Attribute | Description | Type | Accepted values | Default |
|-----------|-------------|------|-----------------|---------|
| `label-width` | Label area width for all items (forwarded to `FormItem`) | number (px) | — | 80 |
| `label-position` | Label position (forwarded) | string | left / right / top | right |
| `inline` | Whether form items are arranged horizontally | boolean | true / false | false |
| `show-message` | Whether to show error messages (forwarded) | boolean | true / false | true |
| `hide-required-asterisk` | Whether to hide the required asterisk (forwarded) | boolean | true / false | false |
| `space` | Gap between form items | number (px) | — | — |

> Universal attributes are listed in [universal_attributes.md](universal_attributes.md) and
> [layout.md](layout.md). Component-specific attributes win on name collisions.

## FormItem attributes

| Attribute | Description | Type | Accepted values | Default |
|-----------|-------------|------|-----------------|---------|
| `label` | Field label text | string | — | — |
| `prop` | Field binding name (used for validation event semantics) | string | — | — |
| `label-width` | This item's label width (overrides Form) | number (px) | — | inherits Form |
| `label-position` | This item's label position (overrides Form) | string | left / right / top | inherits Form |
| `required` | Whether required | boolean | true / false | false |
| `show-message` | Whether to show errors | boolean | true / false | inherits Form |
| `hide-required-asterisk` | Whether to hide the required asterisk | boolean | true / false | inherits Form |
| `font-size` | Label font size | number (px) | — | 14 |
| `type` | Type validation rule | string | number / email / url / phone / date | — |
| `pattern` | Regular expression rule | string | — | — |
| `min` / `max` | Numeric or length range | number | — | — |
| `min-length` / `max-length` | Character length range | number | — | — |
| `message` | Custom error message | string | — | — |

> A `FormItem` should contain exactly one child widget as the input field (except overlay children
> such as `Popup` / `Dialog`). That child's current value is the validation target and is included
> in the `resetFields` initial-value snapshot.

## Events

| Event | Description | Callback arguments |
|-------|-------------|--------------------|
| `@validate` | Dispatched on the corresponding `FormItem` after automatic validation on blur / change | `event.value` (bool, pass or fail), `event.item_data` (prop), `event.old_value` (error message) |

The field's own `@change` / `@blur` still dispatch normally according to the input widget's
conventions.

## Related components

- [Input](input.md)
- [Select](select.md)
- [Button](button.md)
