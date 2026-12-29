# hermit
```bash
# the goal we have here
hermitd start # to start the daemon
hermit user@<ip> -p 112 # default will be of our choice
```

### Goals
- [x] make protocol decision TCP/UDP\
update: using TCP as it is easy for this toy remote shell
- [x] bare minimum command execution\
update: well the command executes fine and also outputs the failure but doesnt return to the client(yet)
- [ ] then maybe basic security
- [ ] shell multiplexing\
note: this would be a challenge for me to think how it should work but it will be fun