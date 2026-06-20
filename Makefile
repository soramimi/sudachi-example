
.PHONY: run build build-capi cpp run-cpp download-dic-small

run: cpp
	echo 吾輩は猫である | ./cpp/myapp

run2:
	echo 吾輩は猫である | ./sudachi.rs/target/release/sudachi -l sudachi.dic -m A


build:
	cargo build --release --manifest-path sudachi.rs/Cargo.toml

build-capi:
	cargo build --offline --release --manifest-path sudachi-capi/Cargo.toml

cpp: build-capi
	$(CXX) cpp/main.cpp -Icpp -Lsudachi-capi/target/release -lsudachi_capi -Wl,-rpath,'$$ORIGIN/../sudachi-capi/target/release' -o cpp/myapp

download-dic-small:
	curl http://sudachi.s3-website-ap-northeast-1.amazonaws.com/sudachidict/sudachi-dictionary-20260428-small.zip -o dic.zip
	unzip -o dic.zip

dic:
	zstd -d dic.zst -o sudachi.dic

