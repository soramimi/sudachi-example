
TEMPLATE = app
TARGET = cpp
CONFIG += console
CONFIG -= qt
INCLUDEPATH += $$PWD/../../sudachi_capi

DESTDIR = $$PWD/../../_bin

LIBS += -L$$PWD/../../sudachi-capi/target/release -lsudachi_capi

LIBS += -lws2_32 -lntdll -luserenv

# Input
HEADERS += \
	../main.h
	../sudachi_capi.h
SOURCES += \
	../main.cpp
