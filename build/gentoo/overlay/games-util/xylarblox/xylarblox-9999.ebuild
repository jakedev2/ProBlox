EAPI=8

RUST_MIN_VER="1.88.0"

inherit cargo desktop flag-o-matic git-r3 xdg

DESCRIPTION="Roblox bootstrapper that runs the macOS client on Linux"
HOMEPAGE="https://github.com/jakedev2/ProBlox"
EGIT_REPO_URI="https://github.com/jakedev2/ProBlox.git"
EGIT_BRANCH="main"

LICENSE="GPL-3 MIT"
SLOT="0"
KEYWORDS="amd64"
IUSE="+native-cpu +rosemary"
RESTRICT="test"

DEPEND="
	>=gui-libs/gtk-4.18:4[gstreamer,wayland]
	>=gui-libs/libadwaita-1.9:1
	net-libs/webkit-gtk:6
"
RDEPEND="
	${DEPEND}
	media-libs/gst-plugins-bad:1.0
	media-libs/gst-plugins-good:1.0
	media-plugins/gst-plugins-libav:1.0
	rosemary? ( games-util/rosemary-xbhq[native-cpu=] )
"
BDEPEND="
	llvm-core/clang
	llvm-core/lld
	virtual/pkgconfig
"

QA_FLAGS_IGNORED="usr/bin/xylarblox.*"

src_unpack() {
	git-r3_src_unpack
	cargo_live_src_unpack
}

src_configure() {
	if use native-cpu; then
		append-flags -march=native
		export RUSTFLAGS="${RUSTFLAGS} -C target-cpu=native"
	fi
	cargo_src_configure --frozen --workspace --bins
}

src_install() {
	dobin "$(cargo_target_dir)"/{xylarblox,xylarblox-web-window}
	domenu data/org.xylarblox.XylarBlox.desktop
	insinto /usr/share
	doins -r data/icons
	dodoc LICENSE-QUADRA
}
