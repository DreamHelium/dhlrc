#ifndef DHLRC_DHUPDATEUI_H
#define DHLRC_DHUPDATEUI_H

#include "dhcore.h"

#include <QDialog>
#include <QFutureWatcher>

class QDialogButtonBox;
class QLabel;
class QPushButton;

/* The "Check for Updates" window.
 *
 * It opens while the check is still running, so the user sees that something
 * is happening instead of a frozen menu; the request itself runs on the global
 * thread pool through `DhCore::checkForUpdate ()`. The result names the local
 * build and the remote one the same way the core does: a release tag when
 * `HEAD` carries one, else a short commit id. */
class DhUpdateUI : public QDialog
{
  Q_OBJECT
public:
  explicit DhUpdateUI (QWidget *parent = nullptr);
  ~DhUpdateUI () override;

  /* Checks once and shows the result modally. */
  static void checkForUpdates (QWidget *parent = nullptr);

private Q_SLOTS:
  void checkFinished ();
  void openPage ();

private:
  /* Starts a check unless one is already running. */
  void startCheck ();

  QLabel *headline = nullptr;
  QLabel *current = nullptr;
  QLabel *latest = nullptr;
  QLabel *detail = nullptr;
  QPushButton *openButton = nullptr;
  QPushButton *retryButton = nullptr;
  QDialogButtonBox *buttons = nullptr;
  QFutureWatcher<DhUpdateInfo> *watcher = nullptr;
  DhUpdateInfo info;
};

#endif // DHLRC_DHUPDATEUI_H
