#include "dhupdateui.h"

#include <QDesktopServices>
#include <QDialogButtonBox>
#include <QFont>
#include <QHBoxLayout>
#include <QLabel>
#include <QPushButton>
#include <QUrl>
#include <QVBoxLayout>
#include <QtConcurrent/QtConcurrentRun>
#include <libintl.h>
#define _(str) gettext (str)

DhUpdateUI::DhUpdateUI (QWidget *parent) : QDialog (parent)
{
  setWindowTitle (_ ("Check for Updates"));
  setModal (true);
  setMinimumWidth (440);

  auto *layout = new QVBoxLayout (this);

  headline = new QLabel (_ ("Checking for updates..."));
  auto headlineFont = headline->font ();
  headlineFont.setBold (true);
  headlineFont.setPointSizeF (headlineFont.pointSizeF () * 1.2);
  headline->setFont (headlineFont);
  headline->setWordWrap (true);
  layout->addWidget (headline);

  current = new QLabel ();
  latest = new QLabel ();
  current->setTextInteractionFlags (Qt::TextSelectableByMouse);
  latest->setTextInteractionFlags (Qt::TextSelectableByMouse);
  layout->addWidget (current);
  layout->addWidget (latest);

  detail = new QLabel ();
  detail->setWordWrap (true);
  detail->setStyleSheet ("color:gray;");
  layout->addWidget (detail);

  openButton = new QPushButton (_ ("Open Release Page"));
  openButton->setEnabled (false);
  retryButton = new QPushButton (_ ("Check Again"));
  connect (openButton, &QPushButton::clicked, this, &DhUpdateUI::openPage);
  connect (retryButton, &QPushButton::clicked, this, &DhUpdateUI::startCheck);

  auto *buttonRow = new QHBoxLayout;
  buttonRow->addWidget (openButton);
  buttonRow->addStretch ();
  buttonRow->addWidget (retryButton);
  layout->addLayout (buttonRow);

  buttons = new QDialogButtonBox (QDialogButtonBox::Close);
  connect (buttons, &QDialogButtonBox::rejected, this, &QDialog::reject);
  connect (buttons, &QDialogButtonBox::accepted, this, &QDialog::accept);
  layout->addWidget (buttons);

  watcher = new QFutureWatcher<DhUpdateInfo> (this);
  connect (watcher, &QFutureWatcher<DhUpdateInfo>::finished, this,
           &DhUpdateUI::checkFinished);

  startCheck ();
}

DhUpdateUI::~DhUpdateUI () = default;

void
DhUpdateUI::checkForUpdates (QWidget *parent)
{
  DhUpdateUI dialog (parent);
  dialog.exec ();
}

void
DhUpdateUI::startCheck ()
{
  if (watcher->isRunning ())
    return;

  headline->setStyleSheet ("");
  headline->setText (_ ("Checking for updates..."));
  current->clear ();
  latest->clear ();
  detail->clear ();
  openButton->setEnabled (false);
  retryButton->setEnabled (false);

  /* The core call blocks on the network, so it must not run on the GUI
   * thread; the watcher delivers the result back to it. */
  watcher->setFuture (
      QtConcurrent::run ([] { return DhCore::checkForUpdate (); }));
}

void
DhUpdateUI::checkFinished ()
{
  info = watcher->result ();
  retryButton->setEnabled (true);

  if (!info.ok)
    {
      headline->setText (_ ("Could not check for updates."));
      headline->setStyleSheet ("color:#c01c28;");
      detail->setText (info.error.isEmpty ()
                           ? _ ("GitHub did not answer. Check the network "
                                "connection and try again.")
                           : info.error);
      return;
    }

  headline->setStyleSheet ("");
  current->setText (QString (_ ("Current: %1")).arg (info.current));
  latest->setText (QString (_ ("Latest: %1")).arg (info.latest));

  if (!info.updateAvailable)
    {
      headline->setText (_ ("You are using the latest version."));
      detail->setText (
          info.kind == DHLRC_UPDATE_RELEASE
              ? QString (_ ("The newest release is %1.")).arg (info.latest)
              : QString (_ ("The newest commit is %1.")).arg (info.latest));
      return;
    }

  headline->setText (_ ("A new version is available."));
  if (info.kind == DHLRC_UPDATE_RELEASE)
    {
      detail->setText (_ ("Open the release page to download it."));
      openButton->setText (_ ("Open Release Page"));
    }
  else
    {
      detail->setText (_ ("New commits have been pushed since this build."));
      openButton->setText (_ ("Open Commit Page"));
    }
  openButton->setEnabled (!info.url.isEmpty ());
}

void
DhUpdateUI::openPage ()
{
  if (info.url.isEmpty ())
    return;
  QDesktopServices::openUrl (QUrl (info.url));
}
