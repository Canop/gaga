<a name="v0.3.0"></a>
### v0.3.0 - 2026/12/25
- `completion` option of commands, to have branches or tags proposed for their arguments
- `checkout` and `merge` commands, with `gco` and `gm` aliases, completing with branches and tags
- `untag` command, completing with tags
- completion of the command name after `gg`

<a name="v0.2.0"></a>
### v0.2.0 - 2026/11/22
- support of non UTF-8 paths
- better error handling

<a name="v0.1.0"></a>
### v0.1.0 - 2026/11/21
- status with numbered files, shown when entering a repository
- numbers and ranges as arguments of the commands defined in the configuration
- `c` to jump to a visited repository, with completion of its name
- `gaga init` for zsh and bash
- `gaga install` adds what's missing in the rc file of the shell and in the configuration file, without changing what's there
