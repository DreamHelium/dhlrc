#ifndef DHLRC_DHCORE_H
#define DHLRC_DHCORE_H

#include "dhlrc_core.h"

#include <QObject>
#include <QString>
#include <QStringList>
#include <QVector>

/* A snapshot of the configuration, mirroring the old `DhConfig` accessors so a
 * caller can move off `DhConfig` one field at a time. */
struct DhConfigData
{
  /* The limit in bytes; the jobs compare it against the free memory. */
  qint64 memoryLimit = 0;
  int limitUnit = 0;
  qint64 elapsedMilliseconds = 0;
  bool selectAllRegionsInLoading = false;
  bool failThenRetry = false;
  bool failDownloadUseCache = false;
  int defaultShowOption = 0;
  bool overrideSetting = false;
  QString baseName;
  QString regionName;
  QString multiRegionNamePattern;
  /* The order the regions of a multi-region file are loaded in: one of
   * DHLRC_REGION_ORDER_*, plus the pattern list the custom mode uses. */
  int multiRegionOrder = 0;
  QString multiRegionOrderRule;
  /* Load limits; zero means no limit. */
  int maxLoadSeconds = 0;
  int maxLoadMemoryMB = 0;
  QString namePatternSampleFile;
  QString namePatternSampleRegion;
  QString description;
  QString author;
  QString overrideVersion;
  QString cacheDirectory;
  QString language;
};

/* One notification the core produced while opening (for example, that it
 * created the configuration file). */
struct DhCoreNotification
{
  int level = 0;
  QString eventId;
  QString title;
  QString text;
};

/* The result of one "check for updates". `current` is the local release tag
 * when `HEAD` was tagged, else its short commit; `latest` is the newest
 * release tag, or the short id of the newest commit when there is no
 * release. `ok` is false when the check could not be made, and `error` then
 * says why. */
struct DhUpdateInfo
{
  bool ok = false;
  QString error;
  QString current;
  QString latest;
  QString url;
  int kind = 0; /* a DhlrcUpdateKind: release or commit */
  bool updateAvailable = false;
};

/* Wraps the Rust core's C ABI: opens the configuration, watches it and hands
 * the values to the UI.
 *
 * The core reloads `config.toml` itself, on a background thread; when it
 * changes, `configChanged` is emitted on the GUI thread. The initial
 * notifications are held until the UI is ready and taken through
 * `takePendingNotifications ()`. */
class DhCore : public QObject
{
  Q_OBJECT
public:
  /* The one instance, or nullptr before `init ()` has run. */
  static DhCore *instance ();
  /* Opens the core. Called once from `main ()`, after `QApplication` exists.
   */
  static void init (QObject *parent = nullptr);

  ~DhCore () override;

  /* One editable setting the core describes: its key, the page it belongs to,
   * the control it wants and the text to show. The strings are message ids. */
  struct SettingInfo
  {
    QString key;
    QString group;
    int type = 0; /* a DhlrcSettingType */
    QString label;
    QString tooltip;
    QStringList choices;
    QString defaultValue;
    bool longText = false;
  };

  /* Every setting, in the order the core lists them. Needs no instance. */
  [[nodiscard]] static QVector<SettingInfo> settings ();

  /* Asks GitHub for the newest release (or commit, when there is no release)
   * and compares it with this build. Blocking, so call it on a worker thread.
   * Needs no instance. */
  [[nodiscard]] static DhUpdateInfo checkForUpdate ();

  /* Reads one setting as text; empty when `key` is unknown. */
  [[nodiscard]] QString settingValue (const QString &key) const;
  /* Writes one setting from text; ignored when `key` is unknown. */
  void setSettingValue (const QString &key, const QString &value);

  [[nodiscard]] QString configPath () const;
  /* The last snapshot read from the core; refreshed on every change. */
  [[nodiscard]] const DhConfigData &config () const;

  /* What loading a file is predicted to cost, from the core's load-time
   * history and the region module's estimate. `ok` is false when the core
   * could not read the file at all (the job then goes ahead unguarded). */
  struct LoadPrediction
  {
    double millis = 0;
    double low = 0;
    double high = 0;
    double memoryBytes = 0;
    double memoryLow = 0;
    double memoryHigh = 0;
    int basis = 3;
    int samples = 0;
    bool ok = false;
  };
  [[nodiscard]] LoadPrediction loadPrediction (const QString &filename) const;

  /* Plugin options. `kind` is 0 for input, 1 for output. */
  [[nodiscard]] bool pluginUseConfigured (const QString &type, int kind) const;
  void setPluginUseConfigured (const QString &type, int kind, bool value);
  /* What `pluginUseConfigured` reports for a plugin that has no saved switch:
   * true for reading (use the saved options), false for writing (ask). A
   * settings dialog's "restore defaults" needs this value. Needs no instance. */
  [[nodiscard]] static bool pluginDefaultUseConfigured (int kind);
  [[nodiscard]] bool pluginGetBool (const QString &type, int kind,
                                    const QString &key, bool *out) const;
  void pluginSetBool (const QString &type, int kind, const QString &key,
                      bool value);
  [[nodiscard]] bool pluginGetInt (const QString &type, int kind,
                                   const QString &key, qint64 *out) const;
  void pluginSetInt (const QString &type, int kind, const QString &key,
                     qint64 value);

  /* Persists the current configuration. */
  bool save ();

  /* True when the loaded `config.toml` was written by an older version. Such a
   * file is no longer migrated: the caller replaces it with the defaults
   * through `resetConfig ()`. */
  [[nodiscard]] bool configNeedsReset () const;
  /* Backs the old `config.toml` up as the fixed name `config.toml.bak` (the
   * previous backup is replaced) and writes the current defaults over it.
   * `backupPath` receives the backup's path; it is left empty when there was
   * no file to back up. Returns false and logs when the core fails. */
  bool resetConfig (QString *backupPath = nullptr);

  /* Turns the desktop notifications on or off (on by default). */
  void setNotificationsEnabled (bool enabled);

  /* The notifications collected while opening; emptied by the call. */
  QVector<DhCoreNotification> takePendingNotifications ();

  /* Re-reads the configuration from the core into the cache. */
  void refresh ();

  /* Tells the open views that the configuration changed from this frontend
   * (the settings dialog applied it). The watcher emits `configChanged` for a
   * change made outside the program, so this is only for the local writer. */
  void notifyConfigChanged ();

  /* The raw C handle, for the places that talk to the core directly (the
   * module libraries, for instance). */
  [[nodiscard]] DhlrcCore *
  handle () const
  {
    return core;
  }

  /* Internal: called by the C trampolines. */
  void addNotification (int level, const char *eventId, const char *title,
                        const char *text);
  /* Runs on the watcher thread; hops to this object's thread with a queued
   * notification describing the change. */
  void requestReload (int level, const char *eventId, const char *title,
                      const char *text);

Q_SIGNALS:
  void configChanged ();

private:
  explicit DhCore (QObject *parent);

  DhlrcCore *core = nullptr;
  DhConfigData cached;
  QVector<DhCoreNotification> pending;
};

#endif // DHLRC_DHCORE_H
