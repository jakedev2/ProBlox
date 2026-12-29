%global debug_package %{nil}
%global app_id org.xylarblox.XylarBlox

Name:           xylarblox
Version:        %{xylarblox_version}
Release:        1
Summary:        Run Roblox Player and Studio on Linux
License:        GPL-3.0-only AND MIT AND OFL-1.1
URL:            https://github.com/jakedev2/ProBlox
Packager:       Mrmariix <248965667+mrmariixx@users.noreply.github.com>
ExclusiveArch:  x86_64

Requires:       adwaita-icon-theme
Requires:       desktop-file-utils
Requires:       gstreamer1-plugin-libav
Requires:       gstreamer1-plugins-bad-free
Requires:       gstreamer1-plugins-good
Requires:       hicolor-icon-theme
Requires:       shared-mime-info
Requires:       xdg-utils
Recommends:     bubblewrap
Recommends:     gstreamer1-plugin-openh264
Recommends:     mesa-vulkan-drivers
Recommends:     xdg-desktop-portal

%description
ProBlox installs the macOS Roblox Player and Roblox Studio and runs them
through Rosemary, keeps both up to date and opens Roblox links from your
browser.

Not affiliated with Roblox Corporation.

%install
install -Dm755 -t %{buildroot}%{_bindir} \
    %{binaries}/xylarblox %{binaries}/xylarblox-web-window
install -Dm644 -t %{buildroot}%{_datadir}/applications \
    %{project}/build/flatpak/%{app_id}.desktop
install -Dm644 -t %{buildroot}%{_metainfodir} \
    %{project}/build/flatpak/%{app_id}.metainfo.xml
install -Dm644 -t %{buildroot}%{_datadir}/mime/packages \
    %{project}/data/%{app_id}.xml
mkdir -p %{buildroot}%{_datadir}/icons
cp -r %{project}/data/icons/hicolor %{buildroot}%{_datadir}/icons/
install -Dm644 -t %{buildroot}%{_datadir}/licenses/%{name} \
    %{project}/LICENSE %{project}/LICENSE-QUADRA %{project}/assets/fonts/*-OFL.txt

%files
%license %{_datadir}/licenses/%{name}
%{_bindir}/xylarblox
%{_bindir}/xylarblox-web-window
%{_datadir}/applications/%{app_id}.desktop
%{_metainfodir}/%{app_id}.metainfo.xml
%{_datadir}/mime/packages/%{app_id}.xml
%{_datadir}/icons/hicolor/*/*/*
