# RPM do AuraFetch desktop. Empacota o binário já compilado (gerar-rpm.sh compila e chama
# o rpmbuild com --define "binario …"); não compila dentro do rpmbuild, porque o Aylis vem
# do crates.io e o alvo do Cargo é o cache comum do Aylis.
Name:           aurafetch
Version:        %{versao}
Release:        1%{?dist}
Summary:        Ferramentas de desenvolvimento: HTTP, RTSP, etiquetas, rede e validadores
License:        MIT
URL:            https://github.com/eder-ferraz-caciano/AuraFetch

# O vídeo ao vivo (RTSP/MJPEG) decodifica pelo GStreamer; o H.265 das câmeras vem do libav
Requires:       gstreamer1
Requires:       gstreamer1-plugins-base
Requires:       gstreamer1-plugins-good
Recommends:     gstreamer1-plugin-libav
Requires:       alsa-lib
Requires:       dbus-libs
Requires:       fontconfig
Recommends:     gnome-keyring
Recommends:     onnxruntime

%description
AuraFetch reúne ferramentas do dia a dia de desenvolvimento num app só: cliente HTTP e
WebSocket com coleções e Runner, câmeras RTSP/MJPEG ao vivo com PTZ, etiquetas ZPL/DPL,
rede (ping, portas, DNS), JWT, cron, hashes, JSON/YAML, diagramas e o Ingest de projetos.

%install
install -Dm0755 %{binario} %{buildroot}%{_bindir}/aurafetch
install -Dm0644 %{fontes}/aurafetch.desktop %{buildroot}%{_datadir}/applications/aurafetch.desktop
install -Dm0644 %{fontes}/aurafetch.png %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/aurafetch.png
install -Dm0644 %{fontes}/LICENSE %{buildroot}%{_datadir}/licenses/aurafetch/LICENSE
install -Dm0644 %{fontes}/NOTICE %{buildroot}%{_datadir}/licenses/aurafetch/NOTICE

%files
%{_bindir}/aurafetch
%{_datadir}/applications/aurafetch.desktop
%{_datadir}/icons/hicolor/256x256/apps/aurafetch.png
%license %{_datadir}/licenses/aurafetch/LICENSE
%license %{_datadir}/licenses/aurafetch/NOTICE

%changelog
* Thu Dec 24 2026 AuraFetch <aurafetch@localhost> - 1.0.0-1
- Primeiro pacote RPM do AuraFetch desktop.
