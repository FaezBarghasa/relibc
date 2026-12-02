include ../config.mk

<<<<<<< HEAD
# If compiling for Redox, SKIP_REDOX must be 1
ifeq ($(SKIP_REDOX),1)
REDOX_FAILING_TESTS=
else
REDOX_FAILING_TESTS=tls \
	futimens \
	mkfifo \
	stdlib/ptsname \
	sys_mman

endif

# Binaries that should generate the same output every time
EXPECT_NAMES=\
	alloca \
	args \
	arpainet \
	assert \
	constructor \
	ctype \
	crypt/blowfish \
	crypt/md5 \
	crypt/pbkdf2 \
	crypt/scrypt \
	crypt/sha256 \
	crypt/sha512 \
	destructor \
	dirent/fdopendir \
	dirent/scandir \
	endian \
	err \
	errno \
	error \
	fcntl/create \
	fcntl/fcntl \
	features \
	fenv \
	fnmatch \
	glob \
	iso646 \
	libgen \
	locale \
	math \
	netdb/getaddrinfo \
	regex \
	select \
	setjmp \
	sigaction \
	sigaltstack \
	signal \
	stdio/all \
	stdio/buffer \
	stdio/dprintf \
	stdio/fgets \
	stdio/fputs \
	stdio/fread \
	stdio/freopen \
	stdio/fseek \
	stdio/fwrite \
	stdio/getc_unget \
  	stdio/getline \
	stdio/mutex \
	stdio/popen \
	stdio/printf \
	stdio/rename \
	stdio/renameat \
	stdio/scanf \
	stdio/setvbuf \
	stdio/sprintf \
	stdio/printf_space_pad \
	stdio/ungetc_ftell \
	stdio/ungetc_multiple \
	stdio/fscanf_offby1 \
	stdio/fscanf \
	stdio/printf_neg_pad \
	stdlib/a64l \
	stdlib/alloc \
	stdlib/atof \
	stdlib/atoi \
	stdlib/div \
	stdlib/env \
	stdlib/mkostemps \
	stdlib/qsort \
	stdlib/rand \
	stdlib/rand48 \
	stdlib/random \
	stdlib/strtod \
	stdlib/strtol \
	stdlib/strtoul \
	stdlib/system \
	string/mem \
	string/memcpy \
	string/memmem \
	string/strcat \
	string/strchr \
	string/strchrnul \
	string/strcpy \
	string/strcspn \
	string/strlen \
	string/strncmp \
	string/strpbrk \
	string/strrchr \
	string/strspn \
	string/strstr \
	string/strtok \
	string/strtok_r \
	string/strsep \
	string/strsignal \
	string/stpcpy \
	string/stpncpy \
	strings \
	sys_stat/chmod \
	sys_stat/lstat \
	sys_stat/fstatat \
	sys_syslog/syslog \
	time/asctime \
	time/constants \
	time/gmtime \
	time/localtime \
	time/localtime_r \
	time/macros \
	time/mktime \
	time/strftime \
	time/strptime \
	time/time \
	time/timegm \
	time/tzset \
	unistd/access \
	unistd/brk \
	unistd/constants \
	unistd/confstr \
	unistd/dup \
	unistd/exec \
	unistd/fchdir \
	unistd/fork \
	unistd/fsync \
	unistd/ftruncate \
	unistd/getopt \
	unistd/getopt_long \
	unistd/pipe \
	unistd/readlinkat \
	unistd/rmdir \
	unistd/sleep \
	unistd/swab \
	unistd/write \
	wchar/fgetwc \
	wchar/fwide \
	wchar/mbrtowc \
	wchar/mbrtowc_restart \
	wchar/mbsrtowcs \
	wchar/printf-on-wchars \
	wchar/putwchar \
	wchar/wscanf \
	wchar/ungetwc \
	wchar/wprintf \
	wchar/wcrtomb \
	wchar/wcpcpy \
	wchar/wcpncpy \
	wchar/wcschr \
	wchar/wcscspn \
	wchar/wcsdup \
	wchar/wcsrchr \
	wchar/wcsrtombs \
	wchar/wcsstr \
	wchar/wcstod \
	wchar/wcstod_overflow \
	wchar/wcstok \
	wchar/wcstol \
	wchar/wcstoimax \
	wchar/wcstoumax \
	wchar/wcscasecmp \
	wchar/wcsncasecmp \
	wchar/wcsnlen \
	wchar/wcsnrtombs \
	wchar/wcswidth \
	wchar/wmem \
	wctype/towlower \
	wctype/towupper \
	mknod \
	mknodat \
	pthread/tls \
	$(REDOX_FAILING_TESTS)
	# TODO: Fix this
	# netdb/netdb \

BUILD?=.

DYNAMIC_ONLY_NAMES=\
	dlfcn \
	dlopen_scopes

# Binaries that may generate varied output
NAMES=\
	$(EXPECT_NAMES) \
	dirent/main \
	dirent/posix_getdents \
	kill-waitpid \
	net/if \
	pty/forkpty \
	psignal \
	pwd \
	sa_restart \
	sigchld \
	signals/kill-self \
	signals/kill0-self \
	signals/kill-invalid \
	signals/kill-permission \
	signals/killpg-esrch \
	signals/killpg-invalid \
	signals/killpg0-self \
	signals/kill-group \
	signals/kill-child \
	signals/killpg-child \
	signals/killpg-self \
	signals/pthread_kill-invalid \
	signals/pthread_kill-child \
	signals/pthread_kill-self \
	signals/pthread_kill0-self \
	signals/raise-compliance \
	signals/sigismember-invalid \
	signals/sigismember-valid \
	signals/sigaddset-add \
	signals/sigdelset-delete \
	signals/signal-h \
	signals/signal-h-2 \
	signals/signal-handle_return \
	signals/signal-handler \
	signals/signal-handler2 \
	signals/signal-ignore \
	signals/signal-invalid \
	signals/signal-uncatchable \
	signals/sigprocmask-3 \
	signals/sigprocmask-4 \
	signals/sigprocmask-5 \
	signals/sigprocmask-6 \
	signals/sigprocmask-7 \
	signals/sigprocmask-8 \
	signals/sigprocmask-9 \
	signals/sigprocmask-10 \
	signals/sigprocmask-11 \
	signals/sigpause-invalid \
	signals/sigpause-revert \
	signals/sigpause-suspend \
	signals/sigprocmask-blocksingle \
	signals/sigrelse-1 \
	signals/sigrelse-2 \
	signals/sigrelse-3 \
	signals/sigset-1 \
	signals/sigset-10 \
	signals/sigset-2 \
	signals/sigset-3 \
	signals/sigset-4 \
	signals/sigset-5 \
	signals/sigset-9 \
	stdio/ctermid \
	stdio/tempnam \
	stdio/tmpnam \
	stdlib/bsearch \
	stdlib/mktemp \
	stdlib/realpath \
	sys_epoll/epoll \
	sys_resource/constants \
	sys_stat/stat \
	sys_statvfs/statvfs \
	sys_utsname/uname \
	time/gettimeofday \
	unistd/chdir \
	unistd/getcwd \
	unistd/gethostname \
	unistd/getid \
	unistd/getpagesize \
	unistd/isatty \
	unistd/link \
	unistd/pathconf \
	unistd/setid \
	unistd/sysconf \
	pthread/main \
	pthread/cleanup \
	pthread/exit \
	pthread/extjoin \
	pthread/once \
	pthread/customstack \
	pthread/barrier \
	pthread/rwlock_trylock \
	pthread/rwlock_randtest \
	pthread/mutex_recursive \
	pthread/timeout \
	grp/getgrouplist \
	grp/getgrgid_r \
	grp/getgrnam_r \
	grp/gr_iter \
	waitpid \
	waitpid_multiple \
	sigqueue
#	resource/getrusage
#	time/times

# Tests run with `expect` (require a .c file and an .exp file
# that takes the produced binary as the first argument)
EXPECT_INPUT_NAMES=\
	unistd/getpass

# TODO: Dynamic linking is currently broken on Redox
# TODO: Some tests in NAMES break the kernel
ifeq ($(SKIP_REDOX),0)
BINS=$(patsubst %,$(BUILD)/bins_static/%,$(NAMES))
BINS+=$(patsubst %,$(BUILD)/bins_dynamic/%,$(NAMES))
BINS+=$(patsubst %,$(BUILD)/bins_dynamic/%,$(DYNAMIC_ONLY_NAMES))
EXPECT_BINS+=$(patsubst %,$(BUILD)/bins_dynamic/%,$(EXPECT_NAMES))
EXPECT_BINS+=$(patsubst %,$(BUILD)/bins_dynamic/%,$(DYNAMIC_ONLY_NAMES))
EXPECT_INPUT_BINS=$(patsubst %,$(BUILD)/bins_expect_input/%,$(EXPECT_INPUT_NAMES))
endif

EXPECT_BINS=$(patsubst %,$(BUILD)/bins_static/%,$(EXPECT_NAMES))
=======
IS_REDOX?=0
IS_STATIC?=0
BUILD?=./build_$(TARGET)
>>>>>>> upstream/master

include ./Makefile.tests.mk

CARGO_TEST?=cargo
TEST_RUNNER?=

.PHONY: all clean run expected verify

all: build

clean:
	rm -rf $(wildcard ./build_*)

build: $(BUILD)/bins_verify/relibc-tests $(BINS) $(EXPECT_BINS) $(EXPECT_INPUT_BINS) support_build

support_build: $(BUILD)/expected \
	$(BUILD)/Makefile \
	$(BUILD)/Makefile.tests.mk \
	$(BUILD)/example_dir \
	$(BUILD)/sys_select/select.c \
	$(BUILD)/locale/fr.in \
	$(BUILD)/stdlib/realpath.c \
	$(BUILD)/stdio/fread.in \
	$(BUILD)/stdio/fscanf_offby1.c \
	$(BUILD)/stdio/fscanf.c \
	$(BUILD)/stdio/stdio.in \
	$(BUILD)/stdio/getline.in \
	$(BUILD)/stdio/ungetc_ftell.c \
	$(BUILD)/sys_stat/stat.c \
	$(BUILD)/unistd/link.c \
	$(BUILD)/wchar/fgetwc.in \
	$(BUILD)/wchar/ungetwc.in

run: build
	$(MAKE) run -C $(BUILD)

run-once: $(BUILD)/bins_verify/relibc-tests $(BUILD)/$(TESTBIN) support_build
	$(MAKE) run-once -C $(BUILD) TESTBIN=$(TESTBIN)

$(BUILD)/bins_verify/relibc-tests: src/main.rs
	mkdir -p $(BUILD)/bins_verify
	RUSTFLAGS="-C target-feature=-crt-static" $(CARGO_TEST) build --release --bin relibc-tests \
		--artifact-dir $(BUILD)/bins_verify --target-dir $(BUILD)/target -Z unstable-options \
		--target $(TARGET)
	rm -rf $(BUILD)/target

$(BUILD)/Makefile: Makefile.run.mk
	cp -a $< "$@"

$(BUILD)/Makefile.tests.mk: Makefile.tests.mk
	cp -a $< "$@"

$(BUILD)/expected: expected
	rm -rf "$@"
	cp -a "$<" $(BUILD)/

$(BUILD)/example_dir: example_dir
	rm -rf "$@"
	cp -a "$<" $(BUILD)/

$(BUILD)/%.in: %.in
	@mkdir -p "$$(dirname "$@")"
	cp "$*.in" "$@"

$(BUILD)/%.c: %.c
	@mkdir -p "$$(dirname "$@")"
	cp "$*.c" "$@"

FLAGS=\
	-fno-builtin \
	-fno-stack-protector \
	-Wall \
	-Wextra \
	-Werror \
	-Wno-deprecated-declarations \
	-pedantic \
	-g \
	-I . \
	-I ../openlibm/include \
	-I ../openlibm/src

STATIC_FLAGS=\
	-static

DYNAMIC_FLAGS=\
	-Wl,--enable-new-dtags \
	-Wl,-export-dynamic

SYSROOT?=$(abspath ../sysroot/$(TARGET)/)
SYSROOT_TARGET?=$(SYSROOT)

$(SYSROOT):
	$(MAKE) -C .. sysroot

NATIVE_LIBC?=0
ifeq ($(NATIVE_LIBC),0)
FLAGS+=\
	-nostdinc \
	-nostdlib \
	-isystem $(SYSROOT)/include \
	$(SYSROOT)/lib/crt0.o \
	$(SYSROOT)/lib/crti.o \
	$(SYSROOT)/lib/crtn.o

ifeq ($(TARGET),aarch64-unknown-redox)
FLAGS+=-mno-outline-atomics
endif

STATIC_FLAGS+=\
	$(SYSROOT)/lib/libc.a

ifeq ($(IS_REDOX),0)
DYNAMIC_FLAGS+=\
	-Wl,-dynamic-linker=$(SYSROOT_TARGET)/lib/$(LD_SONAME) \
	-Wl,-rpath=$(SYSROOT_TARGET)/lib:\$$ORIGIN \
	-L $(SYSROOT)/lib \
	-lc \
	-fpic
else
# TODO: Make -dynamic-linker works
DYNAMIC_FLAGS+=\
	-Wl,-rpath=$(SYSROOT_TARGET)/lib:\$$ORIGIN \
	-L $(SYSROOT)/lib \
	-lc \
	-fpic
endif

DEPS=../sysroot/$(TARGET)

else # ifeq ($(NATIVE_LIBC),1)
DYNAMIC_FLAGS+=\
	-Wl,-rpath=\$$ORIGIN
ifeq ($(IS_REDOX),0)
# glibc
FLAGS+=\
	-D_POSIX_C_SOURCE=200809L \
	-D_DEFAULT_SOURCE \
	-D_XOPEN_SOURCE=700 \
	-D_GNU_SOURCE \
	-lcrypt \
	-lm
else
# hosted redox, no extra options needed
endif
endif

$(BUILD)/bins_static/%_cpp: %.cpp $(DEPS)
	mkdir -p "$$(dirname "$@")"
	$(CC) -x c++ "$<" -x none -o "$@" $(FLAGS) $(STATIC_FLAGS)

$(BUILD)/bins_static/%: %.c $(DEPS)
	mkdir -p "$$(dirname "$@")"
	@$(CC) "$<" -o "$@" $(FLAGS) $(STATIC_FLAGS)

$(BUILD)/bins_expect_input/%: %.c %.exp $(DEPS)
	mkdir -p "$$(dirname "$@")"
	@$(CC) "$<" -o "$@" $(FLAGS) $(STATIC_FLAGS)
	cp "$*.exp" $(addsuffix .exp,"$@")

$(BUILD)/bins_dynamic/%_cpp.so: %.cpp $(DEPS)
	mkdir -p "$$(dirname "$@")"
	@$(CC) -x c++ "$<" -x none -o "$@" -shared -fpic $(FLAGS) $(DYNAMIC_FLAGS)

$(BUILD)/bins_dynamic/%.so: %.c $(DEPS)
	mkdir -p "$$(dirname "$@")"
	@$(CC) "$<" -o "$@" -shared -fpic $(FLAGS) $(DYNAMIC_FLAGS)

# foobar depends on foo
$(BUILD)/bins_dynamic/libfoobar.so: libfoobar.c $(BUILD)/bins_dynamic/libfoo.so $(DEPS)
	mkdir -p "$$(dirname "$@")"
	@$(CC) "$<" -o "$@" -shared -fpic $(FLAGS) $(DYNAMIC_FLAGS) -L $(BUILD)/bins_dynamic -lfoo

$(BUILD)/bins_dynamic/dlfcn: dlfcn.c $(BUILD)/bins_dynamic/sharedlib.so $(BUILD)/bins_dynamic/sharedlib_cpp.so $(DEPS)
	mkdir -p "$$(dirname "$@")"
	@$(CC) "$<" -o "$@" $(FLAGS) $(DYNAMIC_FLAGS)

$(BUILD)/bins_dynamic/dlopen_scopes: dlopen_scopes.c $(BUILD)/bins_dynamic/libfoobar.so $(BUILD)/bins_dynamic/libfoo.so $(DEPS)
	mkdir -p "$$(dirname "$@")"
	@$(CC) "$<" -o "$@" $(FLAGS) $(DYNAMIC_FLAGS)

$(BUILD)/bins_dynamic/%_cpp: %.cpp $(DEPS)
	mkdir -p "$$(dirname "$@")"
	$(CC) -x c++ "$<" -x none -o "$@" $(FLAGS) $(DYNAMIC_FLAGS)

$(BUILD)/bins_dynamic/%: %.c $(DEPS)
	mkdir -p "$$(dirname "$@")"
	@$(CC) "$<" -o "$@" $(FLAGS) $(DYNAMIC_FLAGS)

$(BUILD)/gen/includes: includes.c $(DEPS)
	rm -rf $@.tmp $@
	mkdir -p $@.tmp
	@$(CC) "$<" -H $(FLAGS) $(DYNAMIC_FLAGS) 2> $@.tmp/graph.txt
	sed -i 's|$(SYSROOT)/include/||g' $@.tmp/graph.txt
	mv $@.tmp $@
