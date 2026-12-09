
## MCP

Add openboard to Claude Code with `claude mcp add openboard -- openboard mcp`. Tools: `list_projects`,
`list_tasks`, `get_task`, `search_tasks`, `create_task`, `update_task`, `archive_task`,
`restore_task`. They take the same fields as the command, in snake_case (`append_notes`,
`add_labels`, `include_done`, `archived`). There is no delete tool: archive instead, which the user
can undo in the app.

## Good habits

- Read before you write: `show` the task, or `tasks` the lane, so you don't duplicate work.
- Keep titles short and put detail in notes. Add what you did with `append_notes`.
- Move a task to `doing` when you start it and to `done` when it's finished.
- The data is the user's own. To get rid of a duplicate or dropped item, archive it; delete only